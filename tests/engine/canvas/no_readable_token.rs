//! A token is nowhere where somebody could read it: no file of the app, no answer of a route, no line in the log.
use std::collections::HashMap;
use std::fmt::Write;

use axum::http::StatusCode;
use engine::canvas::login::LoginKind;
use engine::core::secret::Secret;
use engine::core::secret_store::save_secret;
use keyring_core::Entry;
use serde_json::{Value, json};
use support::describe_for_each_login;
use support::fake_canvas::server::FakeAnswer;
use support::fake_canvas::state::{ALWAYS, RENEWAL_OF_SAM, TOKEN_OF_SAM};
use support::fast_time::run_fast;
use support::files::read_tree;

use super::connect::{EXPIRES_ON, post};
use super::proof::make_question;
use super::sync::{Synced, start_followed};
use crate::backup::restore::{back_up, restore};
use crate::core::http::ROUTES;
use crate::core::log::ThreadLog;

/// With signs that look different in an address and in base64.
const NEW_TOKEN: &str = "7~made/up+token=of&sam";
/// Canvas refuses this one.
const WRONG_TOKEN: &str = "7~made/up+token=of&nobody";
/// How every access of the simulated official login begins. Each renewal gives another one.
const ACCESS: &str = "made-up-access-";
const SECRETS: [&str; 5] = [TOKEN_OF_SAM, NEW_TOKEN, WRONG_TOKEN, RENEWAL_OF_SAM, ACCESS];

const BASE64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// The part that is the same whatever stands before and after the value, if it begins at this byte of three.
fn encode_base64(value: &str, start: usize) -> String {
    let bytes = [vec![0; start], value.as_bytes().to_vec()].concat();
    let bit = |at: usize| usize::from(bytes[at / 8] >> (7 - at % 8) & 1);
    let read = |sign: usize| (0..6).fold(0, |sum, at| sum * 2 + bit(sign * 6 + at));
    let signs = (start * 8).div_ceil(6)..bytes.len() * 8 / 6;
    signs.map(|sign| char::from(BASE64[read(sign)])).collect()
}

fn decode_address(bytes: &[u8]) -> Vec<u8> {
    let mut decoded = Vec::new();
    let mut at = 0;
    while at < bytes.len() {
        let hex = bytes.get(at + 1..at + 3).filter(|_| bytes[at] == b'%');
        let sign = hex.and_then(|hex| u8::from_str_radix(std::str::from_utf8(hex).ok()?, 16).ok());
        decoded.push(sign.unwrap_or(bytes[at]));
        at += if sign.is_some() { 3 } else { 1 };
    }
    decoded
}

/// The secret that these bytes hold: as it is, for an address, in base64 or as UTF-16.
fn find_secret(bytes: &[u8]) -> Option<&'static str> {
    // One sign for each byte, because the search of texts is much faster.
    let show = |bytes: &[u8]| -> String { bytes.iter().map(|byte| char::from(*byte)).collect() };
    let texts = [show(bytes), show(&decode_address(bytes))];
    SECRETS.into_iter().find(|secret| {
        let wide =
            |to: fn(u16) -> [u8; 2]| -> Vec<u8> { secret.encode_utf16().flat_map(to).collect() };
        let base64 = [0, 1, 2].map(|start| encode_base64(secret, start));
        let for_addresses = base64
            .clone()
            .map(|it| it.replace('+', "-").replace('/', "_"));
        let mut forms = vec![(*secret).to_owned()];
        forms.extend([show(&wide(u16::to_le_bytes)), show(&wide(u16::to_be_bytes))]);
        forms.extend(base64.into_iter().chain(for_addresses));
        forms
            .iter()
            .any(|form| texts.iter().any(|text| text.contains(form)))
    })
}

#[test]
fn the_search_finds_a_secret_in_every_form() {
    let wide = |to: fn(u16) -> [u8; 2]| NEW_TOKEN.encode_utf16().flat_map(to).collect::<Vec<u8>>();
    let forms: [&[u8]; 9] = [
        NEW_TOKEN.as_bytes(),
        b"7~made%2Fup%2Btoken%3Dof%26sam",
        b"7%7emade%2fup%2btoken%3dof%26sam",
        &wide(u16::to_le_bytes),
        &wide(u16::to_be_bytes),
        // "7~made/up+token=of&sam" alone, after "Bearer " and after "x:", and one for an address.
        b"N35tYWRlL3VwK3Rva2VuPW9mJnNhbQ==",
        b"QmVhcmVyIDd+bWFkZS91cCt0b2tlbj1vZiZzYW0=",
        b"eDo3fm1hZGUvdXArdG9rZW49b2Ymc2Ft",
        b"QmVhcmVyIDd-bWFkZS91cCt0b2tlbj1vZiZzYW0",
    ];
    for form in forms {
        let text = [b"\xff before ", form, b" after"].concat();
        let shown = String::from_utf8_lossy(form);
        assert_eq!(find_secret(&text), Some(NEW_TOKEN), "{shown}");
    }
    assert_eq!(find_secret(b"7~made/up+token, 100% made up %"), None);
}

/// What the app has said and written so far.
struct Watch {
    synced: Synced,
    answers: usize,
}

impl Watch {
    async fn ask(&mut self, method: &str, path: &str, body: Option<Value>) -> StatusCode {
        let answer = self.synced.app.request("ana", method, path, body).await;
        self.answers += 1;
        let headers = format!("{:?}", answer.headers);
        let bytes = [&answer.body, headers.as_bytes()].concat();
        let shown = String::from_utf8_lossy(&bytes);
        assert_eq!(find_secret(&bytes), None, "{method} {path}: {shown}");
        answer.status
    }

    /// Every route, also those that change something, and then every file.
    async fn look_everywhere(&mut self, token: &str) {
        for (method, path, _) in ROUTES {
            let (path, body) = make_question(&self.synced, "ana", token, (method, path));
            run_fast(self.ask(method, &path, body)).await;
            self.synced.wait().await;
        }
        let files = read_tree(self.synced.app.home());
        for needed in ["data/app.db", "data/app.db-wal"] {
            assert!(files.contains_key(needed), "{needed} wasn't looked at");
        }
        assert_eq!(find_in_files(&self.synced), [""; 0]);
    }
}

fn find_in_files(synced: &Synced) -> Vec<String> {
    let files = read_tree(synced.app.home()).into_iter();
    let bad = files.filter(|(name, bytes)| {
        find_secret(name.as_bytes())
            .or_else(|| find_secret(bytes))
            .is_some()
    });
    bad.map(|(name, _)| name).collect()
}

/// What Windows shows of the entries without their content, as in its list of passwords.
fn show_entries() -> String {
    let mut shown = String::new();
    for entry in Entry::search(&HashMap::new()).unwrap() {
        writeln!(
            shown,
            "{:?} {:?}",
            entry.get_specifiers(),
            entry.get_attributes().ok()
        )
        .unwrap();
    }
    shown
}

/// Canvas, or something in between, that says the login back in its answer.
fn make_bad_answers() -> [FakeAnswer; 5] {
    let all = SECRETS.join(" ") + "1-of-sam";
    let address = "https://elsewhere.example/?access_token=7~made%2Fup%2Btoken%3Dof%26sam";
    [
        FakeAnswer::status(400, &all),
        FakeAnswer::status(401, &all),
        FakeAnswer::status(500, &all),
        FakeAnswer::json(format!("[{{\"id\": \"{all}")),
        FakeAnswer::redirect(address),
    ]
}

describe_for_each_login! {
    async fn no_file_no_answer_and_no_log_line_holds_a_token_or_a_renewal(login: LoginKind) {
        let log = ThreadLog::start();
        let synced = start_followed(login).await;
        synced.canvas.change(|state| {
            let sam = state.logins[TOKEN_OF_SAM].clone();
            state.logins.insert(NEW_TOKEN.to_owned(), sam);
        });
        // As the official login will do it, once a school has approved it.
        synced.app.db("ana", |db| {
            let now = "2026-10-06T12:00:00Z".parse().unwrap();
            save_secret(db, "canvas_renewal", "Canvas login", &Secret::new(RENEWAL_OF_SAM), now)
        }).await;
        synced.press_sync_now().await;
        let mut watch = Watch { synced, answers: 0 };
        if login == LoginKind::OfficialLogin {
            let last = watch.synced.canvas.server.asked().pop().unwrap();
            assert_eq!(last.authorization.unwrap(), format!("Bearer {ACCESS}1-of-sam"));
        }
        // A token that Canvas takes would end the official login.
        let token = if login == LoginKind::Token { NEW_TOKEN } else { WRONG_TOKEN };
        watch.look_everywhere(token).await;

        for (minute, answer) in make_bad_answers().into_iter().enumerate() {
            watch.synced.move_clock(&format!("2026-10-06T14:{:02}:00Z", minute * 5));
            // Of one page only, and then of all.
            watch.synced.canvas.interfere("/101/modules", ALWAYS, answer.clone());
            run_fast(watch.synced.press_sync_now()).await;
            for part in ["/courses", "/files"] {
                watch.synced.canvas.interfere(part, ALWAYS, answer.clone());
            }
            watch.look_everywhere(WRONG_TOKEN).await;
            watch.synced.canvas.end_troubles();
            watch.synced.canvas.interfere("/users/self", ALWAYS, answer);
            let body = json!({ "token": NEW_TOKEN, "expires_on": EXPIRES_ON });
            run_fast(watch.ask("POST", "/api/canvas/token", Some(body))).await;
            watch.synced.canvas.end_troubles();
        }
        watch.synced.move_clock("2026-10-06T15:00:00Z");
        for (path, body) in [
            ("/api/canvas/token", json!({ "token": NEW_TOKEN, "wrong": 1 })),
            ("/api/canvas/token", json!([NEW_TOKEN])),
            ("/api/canvas/connect", json!({ "address": 1, "token": NEW_TOKEN })),
            // Pasted into the wrong field.
            ("/api/canvas/check-address", json!({ "address": NEW_TOKEN })),
            ("/api/canvas/check-address", json!({ "address": format!("http://127.0.0.1:1/?access_token={NEW_TOKEN}") })),
        ] {
            let (status, _) = run_fast(watch.ask("POST", path, Some(body))).await;
            assert!(status.is_client_error() || status.is_server_error(), "{path}: {status}");
        }

        // A restore, with its restart.
        let folder = back_up(&watch.synced.app).await;
        assert_eq!(restore(&watch.synced.app, &folder).await.status, StatusCode::OK);
        watch.synced = watch.synced.restart();
        watch.synced.move_clock("2026-10-06T15:10:00Z");
        watch.look_everywhere(NEW_TOKEN).await;
        assert!(watch.answers > 7 * ROUTES.len());

        let entries = show_entries();
        let ana = watch.synced.app.owner("ana").as_str();
        assert!(entries.contains(ana) && entries.contains("canvas_token"), "{entries}");
        assert_eq!(find_secret(entries.as_bytes()), None, "{entries}");
        let log = log.read();
        // The second one comes from a thread for things that take a moment.
        for line in ["a sync was stopped", "a page of Canvas was not read"] {
            assert!(log.contains(line), "{line}: {log}");
        }
        assert_eq!(find_secret(log.as_bytes()), None, "{log}");

        // The search of the files would see one, also in what the database hasn't put into its main file yet.
        let planted = json!({ "sync_minutes": 60, "made_up": NEW_TOKEN });
        watch.synced.app.db("ana", move |db| {
            db.run("INSERT INTO setting (owner_id, key, value) VALUES (:owner_id, 'made_up', :value)",
                json!({ "value": planted.to_string() }))
        }).await;
        assert_eq!(find_in_files(&watch.synced), ["data/app.db-wal"]);
        let export = post(&watch.synced.app, "ana", "/api/export", json!({})).await;
        assert_eq!(export.status, StatusCode::OK);
        assert_eq!(find_in_files(&watch.synced).len(), 2);
    }
}
