//! How the connection to Canvas is, in the one set of words that the page, the tray and Settings show.
use std::time::Duration;

use jiff::civil::Date;
use jiff::tz::TimeZone;
use jiff::{Timestamp, ToSpan};
use rules::canvas::connection_state::{ConnectionState, LastTry, find_connection_state};
use rules::canvas::expiry_reminder::{count_days_left, find_reminder, is_ending};
use rules::ids::Id;
use rules::show_time::show_recent;
use rules::sources::records::RecordKind;
use serde::{Deserialize, Serialize};
use serde_json::json;
use tokio::time::{error::Elapsed, timeout};
use ts_rs::TS;

use super::address::CanvasAddress;
use super::connect::{Connection, TOKEN_LASTS_DAYS, find_connection, find_origin, read_connection};
use super::login::LoginKind;
use super::sync_store::{IS_READ, LAST_PARTS, read_zone};
use super::token_login::{StoredToken, read_token};
use crate::app::Engine;
use crate::core::activity::{Activity, Actor, record_activity};
use crate::core::errors::{AppError, ErrorCode, Result};
use crate::core::owner_db::OwnerDb;
use crate::core::public_fetch::Network;

const TELL_EVERY: Duration = Duration::from_secs(60);

#[derive(Serialize, TS)]
#[ts(export)]
pub struct CanvasInfo {
    connection: Option<CanvasConnection>,
    /// Tomorrow: the first day that a new token can end.
    first_expiry: Date,
    /// 30 days from today: the usual end of a new token, and the latest that Canvas gives a student.
    usual_expiry: Date,
}

#[derive(Serialize, TS)]
#[ts(export)]
struct CanvasConnection {
    /// `None`: what is saved is no address of a school.
    address: Option<CanvasAddress>,
    /// This PC has no token for the address, so nothing but the database says that it is the right one. The student
    /// types it with the new token.
    needs_address: bool,
    expires_on: Option<Date>,
    state: ConnectionState,
    /// The state and how old the data is.
    words: String,
    /// Only how old the data is.
    age: String,
    /// The words are bad news, or ask the student for something.
    is_problem: bool,
    /// A new token is what helps.
    needs_token: bool,
    is_syncing: bool,
}

/// What this PC knows about the login, without asking Canvas.
struct LoginFacts {
    address: Result<CanvasAddress>,
    /// The words say why there is none. An error is that of the store of Windows.
    login: Result<std::result::Result<(), String>>,
    expires_on: Option<Date>,
    days_left: Option<i32>,
}

fn read_login(
    db: &OwnerDb,
    connection: &Connection,
    network: &Network,
    now: Timestamp,
) -> Result<LoginFacts> {
    let origin = find_origin(connection, network);
    let mut expires_on = None;
    let login = match (&origin, connection.kind) {
        (Err(error), _) => Ok(Err(error.message.clone())),
        (Ok(_), LoginKind::OfficialLogin) => Ok(Ok(())),
        (Ok(origin), LoginKind::Token) => read_token(db, origin).map(|token| match token {
            StoredToken::Ready(_, day) => {
                expires_on = Some(day);
                Ok(())
            }
            StoredToken::Absent(words) => Err(words.to_owned()),
        }),
    };
    let zone = find_school_zone(db)?;
    Ok(LoginFacts {
        address: origin.and_then(CanvasAddress::new),
        login,
        expires_on,
        days_left: expires_on.map(|day| count_days_left(day, now, &zone)),
    })
}

/// That of most courses, first of those that the student follows.
fn find_school_zone(db: &OwnerDb) -> Result<TimeZone> {
    let sql = "SELECT time_zone FROM course WHERE owner_id = :owner_id AND time_zone IS NOT NULL
        GROUP BY time_zone ORDER BY sum(coalesce(is_followed, 0)) DESC, count(*) DESC, time_zone";
    let zone: Option<(String,)> = db.get(sql, json!({}))?;
    Ok(read_zone(zone.as_ref().map(|(name,)| name.as_str())))
}

impl Engine {
    pub async fn read_canvas_info(&self, owner: &Id) -> Result<CanvasInfo> {
        let (network, now) = (self.network().clone(), self.now());
        let is_syncing = self.syncs.is_under_way(owner);
        let read = move |db: &OwnerDb| {
            let connection = read_connection(db)?;
            let connection =
                connection.map(|it| describe_connection(db, &it, &network, is_syncing, now));
            connection.transpose()
        };
        let today = self.find_today();
        Ok(CanvasInfo {
            connection: self.with_db(owner, read).await?,
            first_expiry: today.saturating_add(1.day()),
            usual_expiry: today.saturating_add(TOKEN_LASTS_DAYS.days()),
        })
    }

    async fn describe_canvas(&self, owner: &Id) -> String {
        match self.read_canvas_info(owner).await {
            Ok(info) => match info.connection {
                Some(connection) => connection.words,
                None => "Canvas isn't connected".to_owned(),
            },
            Err(error) => {
                tracing::warn!(
                    cause = error.describe_cause(),
                    "the state of Canvas was not read"
                );
                error.message
            }
        }
    }

    /// The words now, and again when a sync begins or ends, and each minute because an age gets old. Never ends.
    pub async fn tell_canvas_state(&self, owner: &Id, show: impl Fn(String)) {
        let mut syncs = self.syncs.news.subscribe();
        loop {
            show(self.describe_canvas(owner).await);
            let news = syncs.changed();
            let _: std::result::Result<_, Elapsed> = timeout(TELL_EVERY, news).await;
        }
    }

    /// For [Sync now]. The answer comes at once, and `is_syncing` tells the rest.
    pub async fn sync_now(&self, owner: &Id) -> Result<()> {
        self.with_db(owner, |db| find_connection(db).map(drop))
            .await?;
        self.start_sync(owner);
        Ok(())
    }
}

fn describe_connection(
    db: &OwnerDb,
    connection: &Connection,
    network: &Network,
    is_syncing: bool,
    now: Timestamp,
) -> Result<CanvasConnection> {
    let facts = read_login(db, connection, network, now)?;
    let has_login = !matches!(facts.login, Ok(Err(_)));
    let last_try = match (&facts.login, connection.last_problem) {
        (Err(_), _) => LastTry::NoAnswer,
        (_, None) => LastTry::Worked,
        (_, Some(ErrorCode::LoginRefused | ErrorCode::DifferentCanvasUser)) => LastTry::Refused,
        (_, Some(ErrorCode::BlockedBySchool | ErrorCode::Blocked)) => LastTry::Blocked,
        (_, Some(_)) => LastTry::NoAnswer,
    };
    let state = find_connection_state(has_login, last_try, facts.days_left);
    let is_read = matches!(state, ConnectionState::Working | ConnectionState::Expiring);
    let mut what = describe_problem(state, &facts, connection.last_problem);
    let not_read = list_not_read(db, now)?;
    if !not_read.is_empty() {
        if is_read {
            what.push("Canvas didn't give everything.".to_owned());
        }
        what.push(format!("Not read: {not_read}."));
    }
    let what = what.join(" ");
    let last_synced_at = find_oldest_data(db, now)?;
    let is_problem = !what.is_empty();
    let age = describe_age(last_synced_at, is_syncing, now);
    let age_in_words = match last_synced_at {
        Some(last) if is_problem => {
            // A moment and not an age: a screen reader reads a problem out each time that its words change.
            let at = show_recent(last, now, &TimeZone::system());
            let verb = if is_read {
                "Synced"
            } else {
                "Showing data from"
            };
            format!("{verb} {at}")
        }
        _ => age.clone(),
    };
    Ok(CanvasConnection {
        needs_address: facts.expires_on.is_none(),
        address: facts.address.ok(),
        expires_on: facts.expires_on,
        state,
        words: if is_problem {
            format!("{what} {age_in_words}.")
        } else {
            age_in_words
        },
        age,
        is_problem,
        needs_token: matches!(state, ConnectionState::Expired | ConnectionState::Expiring),
        is_syncing,
    })
}

/// Whole sentences. None if all is well.
fn describe_problem(
    state: ConnectionState,
    facts: &LoginFacts,
    last_problem: Option<ErrorCode>,
) -> Vec<String> {
    let expiry = facts.expires_on.zip(facts.days_left);
    let expiry = expiry.filter(|(_, days)| is_ending(*days));
    let expiry = expiry.map(|(day, days)| explain_expiry(day, days));
    let what = match (state, &facts.login) {
        (_, Ok(Err(words))) => words.clone(),
        (_, Err(error)) => format!("Canvas can't be read now. {}", error.message),
        (ConnectionState::Expired, _) => match last_problem {
            Some(ErrorCode::DifferentCanvasUser) => {
                "The Canvas token on this PC belongs to another person.".to_owned()
            }
            _ => "Canvas login expired.".to_owned(),
        },
        (ConnectionState::Blocked, _) => "Your school doesn't let apps read Canvas.".to_owned(),
        (ConnectionState::Offline, _) => {
            let words = "Canvas can't be reached. The app tries again by itself.".to_owned();
            // After the last day, only Canvas knows if the token still works.
            let expiry = expiry.filter(|_| facts.days_left >= Some(0));
            return [words].into_iter().chain(expiry).collect();
        }
        (ConnectionState::Expiring | ConnectionState::Working, _) => {
            return expiry.into_iter().collect();
        }
    };
    vec![what]
}

fn explain_expiry(day: Date, days_left: i32) -> String {
    match days_left {
        2.. => format!("Your Canvas token expires in {days_left} days."),
        1 => "Your Canvas token expires tomorrow.".to_owned(),
        0 => "Your Canvas token expires today.".to_owned(),
        _ => format!(
            "Your Canvas token was to expire on {}. It can stop working at any time.",
            day.strftime("%a %b %-d")
        ),
    }
}

/// By the clock of this PC, like every time that the student reads.
fn describe_age(last: Option<Timestamp>, is_syncing: bool, now: Timestamp) -> String {
    let Some(last) = last else {
        let words = if is_syncing {
            "The first sync is under way"
        } else {
            "Nothing was read yet"
        };
        return words.to_owned();
    };
    let minutes = now.duration_since(last).as_mins();
    match minutes {
        _ if is_syncing => "Syncing now".to_owned(),
        0 => "Synced just now".to_owned(),
        1..60 => format!("Synced {minutes} min ago"),
        _ => format!("Synced {}", show_recent(last, now, &TimeZone::system())),
    }
}

/// When the oldest of what the student sees was read, because a run reads only what is due. What is asked for once a day
/// doesn't count, and neither does what the last try didn't get, because the words name it. If it got nothing, all counts.
fn find_oldest_data(db: &OwnerDb, now: Timestamp) -> Result<Option<Timestamp>> {
    let sql = format!(
        "SELECT (SELECT count(*) FROM course WHERE owner_id = :owner_id AND {IS_READ}) > 0,
            coalesce(min(CASE WHEN outcome = 'ok' THEN good_at END), min(good_at))
         FROM (SELECT last.outcome, (SELECT max(finished_at) FROM sync_part AS part
                 WHERE part.owner_id = :owner_id AND part.course_id = last.course_id
                   AND part.kind = last.kind AND part.outcome = 'ok' AND part.finished_at <= :now) AS good_at
               FROM ({LAST_PARTS}) AS last
               JOIN course ON course.owner_id = :owner_id AND course.id = last.course_id
               WHERE NOT last.is_daily AND {IS_READ})"
    );
    let found: Option<(bool, Option<Timestamp>)> = db.get(&sql, json!({ "now": now }))?;
    let (reads_courses, oldest) = found.unwrap_or_default();
    if reads_courses {
        return Ok(oldest);
    }
    // Then the list of courses is all there is.
    let sql = "SELECT max(finished_at) FROM sync_run
        WHERE owner_id = :owner_id AND outcome IN ('ok', 'partial') AND finished_at <= :now";
    let last: Option<(Option<Timestamp>,)> = db.get(sql, json!({ "now": now }))?;
    Ok(last.and_then(|(at,)| at))
}

#[derive(Deserialize)]
struct NotRead {
    short_name: String,
    kind: RecordKind,
}

/// "Bio: files, pages; Art: modules". What the school has closed is not in it, because that is no fault.
fn list_not_read(db: &OwnerDb, now: Timestamp) -> Result<String> {
    let sql = format!(
        "SELECT course.short_name, last.kind FROM ({LAST_PARTS}) AS last
         JOIN course ON course.owner_id = :owner_id AND course.id = last.course_id
         WHERE last.outcome = 'failed' AND {IS_READ}
         ORDER BY course.short_name, last.kind"
    );
    let rows: Vec<NotRead> = db.all(&sql, json!({ "now": now }))?;
    let courses = rows.chunk_by(|one, next| one.short_name == next.short_name);
    let courses = courses.map(|rows| {
        let kinds: Vec<_> = rows.iter().map(|row| row.kind.name().1).collect();
        format!("{}: {}", rows[0].short_name, kinds.join(", "))
    });
    Ok(courses.collect::<Vec<_>>().join("; "))
}

/// 7, 3 and 1 days before the end, each once for each token. Until notifications exist, the entry and the status line
/// are all there is.
pub(super) fn record_reminder(db: &OwnerDb, network: &Network, now: Timestamp) -> Result<()> {
    let connection = find_connection(db)?;
    let facts = read_login(db, &connection, network, now)?;
    facts
        .login?
        .map_err(|words| AppError::new(ErrorCode::LoginRefused, &words))?;
    let Some((day, days_left)) = facts.expires_on.zip(facts.days_left) else {
        return Ok(());
    };
    // Too late to remind. Canvas says whether it still works.
    if days_left < 0 {
        return Ok(());
    }
    // Another day than the one in the database is that of another token, after a restore.
    let given = connection.reminded_days;
    let given = given.filter(|_| connection.expires_on == Some(day));
    let Some(reminder) = find_reminder(days_left, given) else {
        return Ok(());
    };
    db.transaction(|| {
        db.run(
            "UPDATE connection SET expires_on = :day, reminded_days = :reminder
             WHERE owner_id = :owner_id",
            json!({ "day": day, "reminder": reminder }),
        )?;
        let activity = Activity {
            actor: Actor::App,
            area: "canvas",
            kind: "canvas_token_expires",
            summary: explain_expiry(day, days_left)
                .trim_end_matches('.')
                .to_owned(),
            reason: "Without a new token the app can't read Canvas any more".to_owned(),
            undo: None,
        };
        record_activity(db, activity, now).map(drop)
    })
}
