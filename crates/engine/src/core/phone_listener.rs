//! Answers the phone, only while phone access is on. It listens on this PC alone, and Tailscale Serve brings the
//! requests of the phone here.
use std::collections::{BTreeSet, VecDeque};
use std::net::{Ipv4Addr, SocketAddr};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use serde::Serialize;
use tokio::net::TcpListener;
use tokio::sync::{oneshot, watch};
use tokio::task::JoinHandle;
use ts_rs::TS;

use super::access_guard::PhoneLogin;
use super::caller::Caller;
use super::errors::{AppError, ErrorCode, Result};
use super::owner_db::OwnerDb;
use super::settings::{APPROVED_PHONE, PHONE_ACCESS, read_setting, save_setting};
use crate::app::Engine;

/// More than a student has devices with other logins, and few enough to read.
const MOST_WAITING: usize = 5;
/// For the requests that are being answered when it is switched off.
const LONGEST_WAIT_AT_END: Duration = Duration::from_secs(5);

pub struct PhoneAccess {
    port: u16,
    /// Held while it is switched, so that two switches come one after the other.
    running: tokio::sync::Mutex<Option<RunningListener>>,
    memory: Mutex<Memory>,
    /// Says that somebody lost access. It ends every request that the guard let in before.
    access_change: watch::Sender<()>,
}

struct RunningListener {
    stop: oneshot::Sender<()>,
    task: JoinHandle<()>,
}

#[derive(Default)]
struct Memory {
    address: Option<SocketAddr>,
    /// Switched off, even if the setting still says that it is on because that could not be saved.
    is_closed: bool,
    /// The words for the student.
    problem: Option<String>,
    /// Who was refused and could be allowed, the newest last. Gone after a restart: whoever comes again is asked for again.
    waiting: VecDeque<PhoneLogin>,
    /// The reasons of the guard that are in the log already.
    logged_reasons: BTreeSet<&'static str>,
}

/// The part of Settings about the phone.
#[derive(Serialize, TS)]
#[ts(export)]
pub struct PhoneState {
    pub is_on: bool,
    /// Any device with this login gets in.
    pub approved: Option<PhoneLogin>,
    pub waiting: Vec<PhoneLogin>,
}

impl PhoneAccess {
    pub fn new(port: u16) -> Self {
        Self {
            port,
            running: tokio::sync::Mutex::default(),
            memory: Mutex::default(),
            access_change: watch::Sender::default(),
        }
    }

    pub fn address(&self) -> Option<SocketAddr> {
        self.memory().address
    }

    pub fn problem(&self) -> Option<String> {
        self.memory().problem.clone()
    }

    /// To be asked after `watch_access`, so that no switch falls between the two.
    pub fn is_closed(&self) -> bool {
        self.memory().is_closed
    }

    pub fn watch_access(&self) -> watch::Receiver<()> {
        self.access_change.subscribe()
    }

    pub fn is_new_reason(&self, reason: &'static str) -> bool {
        self.memory().logged_reasons.insert(reason)
    }

    /// One place for each login, with the address that it used last.
    pub fn remember(&self, visitor: PhoneLogin) {
        let waiting = &mut self.memory().waiting;
        if waiting.contains(&visitor) {
            return;
        }
        waiting.retain(|other| other.login != visitor.login);
        if waiting.len() == MOST_WAITING {
            waiting.pop_front();
        }
        waiting.push_back(visitor);
    }

    fn forget(&self, visitor: &PhoneLogin) {
        self.memory().waiting.retain(|other| other != visitor);
    }

    fn memory(&self) -> MutexGuard<'_, Memory> {
        self.memory.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Engine {
    /// At the start of the app: listens if phone access was on.
    pub async fn start_phone_access(&self) {
        let mut running = self.phone.running.lock().await;
        match self.read_phone_state().await {
            // Closed already means that the student was faster, and that it could not be saved.
            Ok(state) if state.is_on && !self.phone.is_closed() && running.is_none() => {
                *running = self.listen().await;
            }
            Ok(_) => {}
            Err(error) => {
                tracing::error!(code = ?error.code, cause = error.describe_cause(), "phone access was not read");
            }
        }
    }

    pub async fn switch_phone_access(&self, is_on: bool) -> Result<()> {
        let mut running = self.phone.running.lock().await;
        let owner = self.owner_of(&Caller::Phone);
        let saved = self
            .with_db(&owner, move |db| save_setting(db, &PHONE_ACCESS, &is_on))
            .await;
        if is_on {
            saved?;
            if running.is_none() {
                *running = self.listen().await;
            }
            return Ok(());
        }
        // Closed in any case, also if it could not be saved.
        let problem = saved.is_err().then(|| {
            "Phone access is closed for now, but the app couldn't save that. Turn it off again in Settings."
                .to_owned()
        });
        *self.phone.memory() = Memory {
            is_closed: true,
            problem,
            ..Memory::default()
        };
        self.phone.access_change.send_replace(());
        if let Some(listener) = running.take() {
            // An error only means that it has already ended.
            let _ = listener.stop.send(());
            if tokio::time::timeout(LONGEST_WAIT_AT_END, listener.task)
                .await
                .is_err()
            {
                tracing::warn!(
                    "a request of the phone still runs after phone access was switched off"
                );
            }
        }
        saved
    }

    /// A port in use is told in the status line, and the app goes on.
    async fn listen(&self) -> Option<RunningListener> {
        let port = self.phone.port;
        // Never another address, so no other device can knock, and Windows Firewall has nothing to ask.
        let opened = TcpListener::bind((Ipv4Addr::LOCALHOST, port)).await;
        let opened = opened.and_then(|listener| Ok((listener.local_addr()?, listener)));
        let (address, listener) = match opened {
            Ok(opened) => opened,
            Err(error) => {
                tracing::error!(port, cause = %error, "the phone listener did not start");
                self.phone.memory().problem = Some(format!(
                    "Your phone can't reach the app, because port {port} is not free. Close the program that uses it, then turn phone access off and on."
                ));
                return None;
            }
        };
        // Before the first answer, or the guard would still refuse it.
        {
            let mut memory = self.phone.memory();
            memory.address = Some(address);
            memory.problem = None;
            memory.is_closed = false;
        }
        let (stop, stopped) = oneshot::channel();
        let server = axum::serve(listener, self.router(Caller::Phone))
            .with_graceful_shutdown(async { drop(stopped.await) });
        let task = tokio::spawn(async move {
            if let Err(error) = server.await {
                tracing::error!(cause = %error, "the phone listener ended");
            }
        });
        Some(RunningListener { stop, task })
    }

    /// Only somebody who was just refused, so that no login is approved that the student didn't see.
    pub async fn allow_phone(&self, visitor: PhoneLogin) -> Result<()> {
        if !self.phone.memory().waiting.contains(&visitor) {
            return Err(AppError::new(
                ErrorCode::NotFound,
                "This phone isn't waiting any more. Open the address on it again.",
            ));
        }
        let owner = self.owner_of(&Caller::Phone);
        let approved = Some(visitor.clone());
        self.with_db(&owner, move |db| {
            save_setting(db, &APPROVED_PHONE, &approved)
        })
        .await?;
        self.phone.forget(&visitor);
        // The one that was allowed before is out.
        self.phone.access_change.send_replace(());
        Ok(())
    }

    /// Whoever waits goes off the list, and whoever was allowed loses access.
    pub async fn refuse_phone(&self, visitor: PhoneLogin) -> Result<()> {
        self.phone.forget(&visitor);
        let owner = self.owner_of(&Caller::Phone);
        let take_back = move |db: &OwnerDb| {
            db.transaction(|| {
                let is_approved = read_setting(db, &APPROVED_PHONE)?.as_ref() == Some(&visitor);
                if is_approved {
                    save_setting(db, &APPROVED_PHONE, &None)?;
                }
                Ok(is_approved)
            })
        };
        if self.with_db(&owner, take_back).await? {
            self.phone.access_change.send_replace(());
        }
        Ok(())
    }

    pub async fn read_phone_state(&self) -> Result<PhoneState> {
        let owner = self.owner_of(&Caller::Phone);
        let read = |db: &OwnerDb| {
            Ok((
                read_setting(db, &PHONE_ACCESS)?,
                read_setting(db, &APPROVED_PHONE)?,
            ))
        };
        let (is_on, approved) = self.with_db(&owner, read).await?;
        let waiting = self.phone.memory().waiting.iter().cloned().collect();
        Ok(PhoneState {
            is_on,
            approved,
            waiting,
        })
    }
}
