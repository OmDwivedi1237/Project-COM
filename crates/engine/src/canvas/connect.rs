//! Connecting Canvas, and a new token for the same person. Nothing is saved before Canvas itself has said who it is.
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use jiff::Timestamp;
use jiff::civil::Date;
use jiff::tz::TimeZone;
use rules::ids::Id;
use serde::Deserialize;
use serde_json::json;

use super::address::{CanvasAddress, find_canvas, normalize_address};
use super::canvas_source::CanvasSource;
use super::login::{CanvasLogin, LoginKind};
use super::map_records::CanvasPerson;
use super::token_login::{StoredToken, TOKEN, TokenLogin, make_token, read_token, save_token};
use crate::app::Engine;
use crate::backup::stops::pass_step;
use crate::core::activity::{Activity, Actor, record_activity};
use crate::core::errors::{AppError, ErrorCode, Result};
use crate::core::owner_db::{OwnerDb, make_id};
use crate::core::public_fetch::Network;
use crate::core::secret::Secret;
use crate::core::secret_store::{delete_secret, read_secret, take_back_secret};

/// Canvas gives a student's token no more than this.
pub(super) const TOKEN_LASTS_DAYS: i64 = 30;

/// The one source of each owner's connection, because only one at a time may ask Canvas.
#[derive(Default)]
pub struct OpenSources(Mutex<BTreeMap<Id, Arc<CanvasSource>>>);

impl OpenSources {
    fn lock(&self) -> MutexGuard<'_, BTreeMap<Id, Arc<CanvasSource>>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(super) fn is_current(&self, owner: &Id, source: &Arc<CanvasSource>) -> bool {
        let sources = self.lock();
        sources.get(owner).is_some_and(|it| Arc::ptr_eq(it, source))
    }
}

#[derive(Deserialize)]
pub(super) struct Connection {
    pub(super) source_id: Id,
    pub(super) kind: LoginKind,
    base_url: String,
    pub(super) canvas_user_id: String,
    /// Only a copy. The one that counts is kept with the token.
    pub(super) expires_on: Option<Date>,
    pub(super) reminded_days: Option<i32>,
    pub(super) last_problem: Option<ErrorCode>,
}

/// A login that Canvas has let in.
struct ProvenLogin {
    source: Arc<CanvasSource>,
    token: Secret,
    person: CanvasPerson,
    expires_on: Date,
}

impl Engine {
    pub async fn check_canvas_address(&self, typed: &str) -> Result<CanvasAddress> {
        CanvasAddress::new(find_canvas(typed, self.network()).await?)
    }

    /// Gives back the name of the student, for the greeting.
    pub async fn connect_canvas(
        &self,
        owner: &Id,
        address: &str,
        token: &str,
        expires_on: Option<Date>,
    ) -> Result<Option<String>> {
        let token = read_pasted(token)?;
        let expires_on = self.check_expiry(expires_on)?;
        self.with_db(owner, refuse_second_connection).await?;
        let origin = find_canvas(address, self.network()).await?;
        let login = self.prove(&origin, token, expires_on).await?;
        let name = login.person.name.clone();
        let home = Arc::clone(&self.home);
        self.save_login(owner, login, move |db, login, now| {
            refuse_second_connection(db)?;
            save_token(db, &origin, login.expires_on, &login.token, now)?;
            pass_step(&home, "token stored");
            db.transaction(|| add_connection(db, &origin, login, now))
                .inspect_err(|_| {
                    if let Err(error) = delete_secret(db, TOKEN) {
                        tracing::error!(cause = error.describe_cause(), "a token stayed behind");
                    }
                })
        })
        .await?;
        Ok(name)
    }

    /// The old token stays until everything about the new one is saved.
    pub async fn replace_canvas_token(
        &self,
        owner: &Id,
        address: Option<String>,
        token: &str,
        expires_on: Option<Date>,
    ) -> Result<()> {
        let token = read_pasted(token)?;
        let expires_on = self.check_expiry(expires_on)?;
        let network = self.network().clone();
        let confirm = move |db: &OwnerDb| {
            let origin = find_origin(&find_connection(db)?, &network)?;
            if let StoredToken::Absent(_) = read_token(db, &origin)? {
                compare_addresses(address.as_deref(), &origin, &network)?;
            }
            Ok(origin)
        };
        let origin = self.with_db(owner, confirm).await?;
        let login = self.prove(&origin, token, expires_on).await?;
        let home = Arc::clone(&self.home);
        self.save_login(owner, login, move |db, login, now| {
            // Read again: this one can't change any more until all of it is saved.
            if find_connection(db)?.canvas_user_id != login.person.external_id {
                return Err(AppError::new(
                    ErrorCode::DifferentCanvasUser,
                    "This token belongs to another person in Canvas. Nothing was changed. Log in to Canvas as yourself, then make a token there.",
                ));
            }
            let old = read_secret(db, TOKEN)?;
            save_token(db, &origin, login.expires_on, &login.token, now)?;
            pass_step(&home, "token stored");
            let saved = db.transaction(|| change_connection(db, login, now));
            saved.map_err(|error| match take_back_secret(db, TOKEN, old.as_ref()) {
                Ok(()) => error,
                Err(second) => {
                    tracing::error!(cause = second.describe_cause(), "the old token is lost");
                    AppError {
                        message: "The new token could not be saved, and the old one could not be put back. Enter a token again.".to_owned(),
                        ..error
                    }
                }
            })
        })
        .await
    }

    /// Alone, so that no token comes into the store of Windows while "Delete everything" empties it. In one piece, so that
    /// no other request sees a half of it.
    async fn save_login(
        &self,
        owner: &Id,
        login: ProvenLogin,
        save: impl FnOnce(&OwnerDb, &ProvenLogin, Timestamp) -> Result<()> + Send + 'static,
    ) -> Result<()> {
        let id = owner.clone();
        self.work_alone(false, move |engine| {
            engine.with_db_here(&id, |db| {
                save(db, &login, engine.now())?;
                engine.canvas.lock().insert(id.clone(), login.source);
                Ok(())
            })
        })
        .await?;
        self.start_sync(owner);
        Ok(())
    }

    /// What asks Canvas for this student.
    pub async fn open_canvas(&self, owner: &Id) -> Result<Arc<CanvasSource>> {
        let (engine, id) = (self.clone(), owner.clone());
        let open = move |db: &OwnerDb| {
            let connection = find_connection(db)?;
            // The sync has found it out. Until there is another token, nothing may ask for the courses of that person.
            if connection.last_problem == Some(ErrorCode::DifferentCanvasUser) {
                let words = "The Canvas token on this PC belongs to another person.";
                return Err(ask_for_token(ErrorCode::DifferentCanvasUser, words));
            }
            if let Some(source) = engine.canvas.lock().get(&id) {
                return Ok(Arc::clone(source));
            }
            let origin = find_origin(&connection, engine.network())?;
            let token = match read_token(db, &origin)? {
                StoredToken::Ready(token, _) => token,
                StoredToken::Absent(words) => {
                    return Err(ask_for_token(ErrorCode::LoginRefused, words));
                }
            };
            let login = Arc::new(TokenLogin::new(token));
            let source = CanvasSource::new(&origin, login, engine.network().clone())?;
            let source = Arc::new(source);
            engine.canvas.lock().insert(id, Arc::clone(&source));
            Ok(source)
        };
        self.with_db(owner, open).await
    }

    /// Whether the login still works. `false`: another login has replaced this one, so its answer says nothing any more.
    /// What only the student or the school can change stays, also while Canvas can't be reached.
    pub async fn save_canvas_answer(
        &self,
        owner: &Id,
        source: &Arc<CanvasSource>,
        problem: Option<ErrorCode>,
    ) -> Result<bool> {
        let save = move |db: &OwnerDb| {
            let sql = "UPDATE connection SET
                last_problem = CASE WHEN :problem IN ('offline', 'canvas_busy') AND last_problem IN
                    ('login_refused', 'blocked', 'blocked_by_school', 'different_canvas_user')
                    THEN last_problem ELSE :problem END
                WHERE owner_id = :owner_id";
            db.run(sql, json!({ "problem": problem }))
        };
        let saved = self.with_db_of(owner, source, save).await?;
        Ok(saved.is_some())
    }

    /// For tests with another login than the token of the student.
    #[cfg(feature = "test-routes")]
    pub fn use_canvas_source(&self, owner: &Id, source: Arc<CanvasSource>) {
        self.canvas.lock().insert(owner.clone(), source);
    }

    async fn prove(&self, origin: &str, token: Secret, expires_on: Date) -> Result<ProvenLogin> {
        let login = Arc::new(TokenLogin::new(token));
        let source = CanvasSource::new(origin, login.clone(), self.network().clone())?;
        let person = source.who_am_i().await;
        let person = person.map_err(|error| match error.code {
            ErrorCode::LoginRefused => AppError {
                message: "Canvas refused this token. Copy it again. Canvas shows it only once, so you may have to make a new one.".to_owned(),
                ..error
            },
            ErrorCode::CanvasBusy => AppError {
                message: "Canvas is busy. Nothing was saved. Try again in a few minutes."
                    .to_owned(),
                ..error
            },
            _ => error,
        })?;
        Ok(ProvenLogin {
            source: Arc::new(source),
            token: login.get_access().await?,
            person,
            expires_on,
        })
    }

    fn check_expiry(&self, expires_on: Option<Date>) -> Result<Date> {
        let refuse = |words| AppError::new(ErrorCode::BadRequest, words);
        let expires_on = expires_on
            .ok_or_else(|| refuse("Enter the day on which the token expires. Canvas shows it."))?;
        if expires_on <= self.find_today() {
            return Err(refuse(
                "The day on which the token expires must be after today.",
            ));
        }
        Ok(expires_on)
    }

    /// By the clock of this PC. The time zone of the school isn't known before the first login.
    pub(super) fn find_today(&self) -> Date {
        self.now().to_zoned(TimeZone::system()).date()
    }
}

fn ask_for_token(code: ErrorCode, why: &str) -> AppError {
    let words = format!("{why} Use \"Replace token\" in Settings on your PC.");
    AppError::new(code, &words)
}

fn read_pasted(token: &str) -> Result<Secret> {
    let words = "This is not a whole token. Copy it again in Canvas, then paste it here.";
    make_token(token).ok_or_else(|| AppError::new(ErrorCode::BadRequest, words))
}

/// The one address that is shown, compared and asked. The parser of addresses reads some texts differently than a person.
pub(super) fn find_origin(connection: &Connection, network: &Network) -> Result<String> {
    normalize_address(&connection.base_url, network).map_err(|error| AppError {
        message: "The saved address of Canvas can't be used. The restored data may have been changed. Restore another backup, or use \"Delete everything\" and connect again.".to_owned(),
        code: ErrorCode::WrongAddress,
        ..error
    })
}

/// What the student typed has to be the saved address, because that one can come from a backup that somebody has changed.
fn compare_addresses(typed: Option<&str>, origin: &str, network: &Network) -> Result<()> {
    let refuse = |words: &str| AppError::new(ErrorCode::WrongAddress, words);
    let typed = typed.filter(|typed| !typed.trim().is_empty());
    let typed = typed.ok_or_else(|| refuse("Type the address of your school's Canvas."))?;
    let typed = normalize_address(typed, network).map_err(|error| refuse(&error.message))?;
    if typed == origin {
        return Ok(());
    }
    // Without the saved address: whoever reads it here types it, and then it confirms nothing.
    Err(refuse(
        "This isn't the address that the restored data was saved with. Nothing was sent. If your school has two addresses for Canvas, try the other one. If not, the data may have been changed: restore another backup, or use \"Delete everything\" and connect again.",
    ))
}

pub(super) fn read_connection(db: &OwnerDb) -> Result<Option<Connection>> {
    let sql =
        "SELECT source_id, kind, base_url, canvas_user_id, expires_on, reminded_days, last_problem
        FROM connection WHERE owner_id = :owner_id";
    db.get(sql, json!({}))
}

pub(super) fn find_connection(db: &OwnerDb) -> Result<Connection> {
    let words = "Canvas isn't connected yet. Connect it first.";
    read_connection(db)?.ok_or_else(|| AppError::new(ErrorCode::NotFound, words))
}

fn refuse_second_connection(db: &OwnerDb) -> Result<()> {
    let words = "Canvas is already connected. For a new token, use \"Replace token\" in Settings.";
    match read_connection(db)? {
        Some(_) => Err(AppError::new(ErrorCode::Conflict, words)),
        None => Ok(()),
    }
}

fn add_connection(db: &OwnerDb, origin: &str, login: &ProvenLogin, now: Timestamp) -> Result<()> {
    let source_id = make_id();
    let host = CanvasAddress::new(origin.to_owned())?.host;
    db.run(
        "INSERT INTO source (owner_id, id, kind, label, created_at)
         VALUES (:owner_id, :id, 'canvas_api', :label, :now)",
        json!({ "id": source_id, "label": host, "now": now }),
    )?;
    db.run(
        "INSERT INTO connection
           (owner_id, id, source_id, kind, base_url, canvas_user_id, expires_on)
         VALUES (:owner_id, :id, :source, 'token', :origin, :user, :expires_on)",
        json!({
            "id": make_id(),
            "source": source_id,
            "origin": origin,
            "user": login.person.external_id,
            "expires_on": login.expires_on,
        }),
    )?;
    let summary = format!("Connected Canvas at {host}");
    record_login(db, "canvas_connected", summary, now)
}

fn change_connection(db: &OwnerDb, login: &ProvenLogin, now: Timestamp) -> Result<()> {
    db.run(
        "UPDATE connection SET expires_on = :expires_on, last_problem = NULL,
           reminded_days = NULL
         WHERE owner_id = :owner_id",
        json!({ "expires_on": login.expires_on }),
    )?;
    let day = login.expires_on.strftime("%B %-d, %Y");
    let summary = format!("Replaced the Canvas token. The new one expires on {day}");
    record_login(db, "canvas_token_replaced", summary, now)
}

fn record_login(db: &OwnerDb, kind: &str, summary: String, now: Timestamp) -> Result<()> {
    let activity = Activity {
        actor: Actor::User,
        area: "canvas",
        kind,
        summary: format!("{summary}. This can't be undone."),
        reason: "You entered a token".to_owned(),
        undo: None,
    };
    record_activity(db, activity, now).map(drop)
}
