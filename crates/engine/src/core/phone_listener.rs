//! Answers the phone, only while phone access is on. It listens on this PC alone, and Tailscale Serve brings the
//! requests of the phone here.
use std::collections::VecDeque;
use std::net::{Ipv4Addr, SocketAddr};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use serde::Serialize;
use tokio::net::TcpListener;
use tokio::sync::oneshot;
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
}

struct RunningListener {
    stop: oneshot::Sender<()>,
    task: JoinHandle<()>,
}

#[derive(Default)]
struct Memory {
    address: Option<SocketAddr>,
    /// The words for the student.
    problem: Option<String>,
    /// Who was refused and could be allowed, the newest last. Gone after a restart: whoever comes again is asked for again.
    waiting: VecDeque<PhoneLogin>,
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
        }
    }

    pub fn address(&self) -> Option<SocketAddr> {
        self.memory().address
    }

    pub fn problem(&self) -> Option<String> {
        self.memory().problem.clone()
    }

    pub fn remember(&self, visitor: PhoneLogin) {
        let waiting = &mut self.memory().waiting;
        if waiting.contains(&visitor) {
            return;
        }
        if waiting.len() == MOST_WAITING {
            waiting.pop_front();
        }
        waiting.push_back(visitor);
    }

    pub fn forget(&self, visitor: &PhoneLogin) {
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
            Ok(state) if state.is_on && running.is_none() => *running = self.listen().await,
            Ok(_) => {}
            Err(error) => {
                tracing::error!(code = ?error.code, cause = error.describe_cause(), "phone access was not read");
            }
        }
    }

    pub async fn switch_phone_access(&self, is_on: bool) -> Result<()> {
        let mut running = self.phone.running.lock().await;
        let owner = self.owner_of(&Caller::Phone);
        // First, because from then on the guard refuses everybody.
        self.with_db(&owner, move |db| save_setting(db, &PHONE_ACCESS, &is_on))
            .await?;
        if is_on {
            if running.is_none() {
                *running = self.listen().await;
            }
            return Ok(());
        }
        *self.phone.memory() = Memory::default();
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
        Ok(())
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
        let (stop, stopped) = oneshot::channel();
        let server = axum::serve(listener, self.router(Caller::Phone))
            .with_graceful_shutdown(async { drop(stopped.await) });
        let task = tokio::spawn(async move {
            if let Err(error) = server.await {
                tracing::error!(cause = %error, "the phone listener ended");
            }
        });
        let mut memory = self.phone.memory();
        memory.address = Some(address);
        memory.problem = None;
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
