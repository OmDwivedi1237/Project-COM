//! The phone, as Tailscale Serve passes its requests on.
use axum::http::{Request, header, request::Builder};
use engine::app::Engine;
use engine::core::access_guard::PhoneLogin;
use engine::core::caller::Caller;
use engine::core::errors::Result;
use engine::core::owner_db::OwnerDb;
use engine::core::settings::{APPROVED_PHONE, PHONE_ACCESS, save_setting};

pub const LOGIN: &str = "sam@example.com";
pub const HOST: &str = "made-up-pc.tail0000.ts.net";
pub const ORIGIN: &str = "https://made-up-pc.tail0000.ts.net";

/// Everything that the guard wants to see, also for a change with JSON. Tests take away or replace one thing.
pub fn from_phone(method: &str, path: &str) -> Builder {
    let request = Request::builder()
        .method(method)
        .uri(path)
        .header(header::HOST, HOST)
        .header("Tailscale-User-Login", LOGIN);
    if method == "GET" || method == "HEAD" {
        return request;
    }
    request
        .header(header::ORIGIN, ORIGIN)
        .header(header::CONTENT_TYPE, "application/json")
}

/// Phone access is on, and this one login is allowed.
pub async fn approve_phone(engine: &Engine) -> Result<()> {
    let owner = engine.owner_of(&Caller::Phone);
    let approved = Some(PhoneLogin {
        login: LOGIN.to_owned(),
        host: HOST.to_owned(),
    });
    let save = move |db: &OwnerDb| {
        save_setting(db, &PHONE_ACCESS, &true)?;
        save_setting(db, &APPROVED_PHONE, &approved)
    };
    engine.with_db(&owner, save).await
}
