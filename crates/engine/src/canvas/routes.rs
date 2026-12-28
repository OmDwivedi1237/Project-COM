//! What takes a token is only for the window, and no answer ever has one in it.
use axum::extract::{Path, State};
use axum::routing::{get, post};
use axum::{Json, Router};
use jiff::civil::Date;
use rules::ids::Id;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::address::CanvasAddress;
use super::canvas_source::CourseState;
use super::courses::{Course, CourseChoice, CoursesRead, choose_courses, list_courses};
use super::files::SavedCopy;
use super::followed_courses::{FollowedCourse, list_followed};
use super::status::CanvasInfo;
use crate::app::Engine;
use crate::core::caller::Caller;
use crate::core::errors::Result;
use crate::core::http::{Input, pc_only};
use crate::core::owner_db::OwnerDb;

pub fn routes() -> Router<Engine> {
    let for_the_window = Router::new()
        .route("/api/canvas/check-address", post(check_address))
        .route("/api/canvas/connect", post(connect))
        .route("/api/canvas/token", post(replace_token))
        .route("/api/files/{record_id}/save", post(save_copy))
        .route_layer(pc_only());
    Router::new()
        .route("/api/canvas", get(read_info))
        .route("/api/canvas/sync", post(sync_now))
        .route("/api/courses", get(show_courses).post(save_choice))
        .route("/api/courses/read", post(read_courses))
        .route("/api/courses/followed", get(show_followed))
        .merge(for_the_window)
}

async fn read_info(State(engine): State<Engine>, caller: Caller) -> Result<Json<CanvasInfo>> {
    let owner = engine.owner_of(&caller);
    engine.read_canvas_info(&owner).await.map(Json)
}

async fn sync_now(State(engine): State<Engine>, caller: Caller) -> Result<()> {
    engine.sync_now(&engine.owner_of(&caller)).await
}

#[derive(Deserialize, TS)]
#[serde(deny_unknown_fields)]
#[ts(export)]
struct TypedAddress {
    address: String,
}

async fn check_address(
    State(engine): State<Engine>,
    Input(typed): Input<TypedAddress>,
) -> Result<Json<CanvasAddress>> {
    engine.check_canvas_address(&typed.address).await.map(Json)
}

/// No `Debug` here and below, so that no log can show the token.
#[derive(Deserialize, TS)]
#[serde(deny_unknown_fields)]
#[ts(export)]
struct NewConnection {
    address: String,
    token: String,
    expires_on: Option<Date>,
}

#[derive(Serialize, TS)]
#[ts(export)]
struct Connected {
    /// Of the student, as Canvas has it.
    name: Option<String>,
}

async fn connect(
    State(engine): State<Engine>,
    caller: Caller,
    Input(new): Input<NewConnection>,
) -> Result<Json<Connected>> {
    let owner = engine.owner_of(&caller);
    let name = engine
        .connect_canvas(&owner, &new.address, &new.token, new.expires_on)
        .await?;
    Ok(Json(Connected { name }))
}

#[derive(Deserialize, TS)]
#[serde(deny_unknown_fields)]
#[ts(export)]
struct NewToken {
    /// Only if the connection `needs_address`.
    address: Option<String>,
    token: String,
    expires_on: Option<Date>,
}

async fn replace_token(
    State(engine): State<Engine>,
    caller: Caller,
    Input(new): Input<NewToken>,
) -> Result<()> {
    let owner = engine.owner_of(&caller);
    engine
        .replace_canvas_token(&owner, new.address, &new.token, new.expires_on)
        .await
}

async fn save_copy(
    State(engine): State<Engine>,
    caller: Caller,
    Path(record_id): Path<Id>,
) -> Result<Json<SavedCopy>> {
    let owner = engine.owner_of(&caller);
    engine.save_copy(&owner, &record_id).await.map(Json)
}

async fn show_courses(State(engine): State<Engine>, caller: Caller) -> Result<Json<Vec<Course>>> {
    let now = engine.now();
    let list = move |db: &OwnerDb| list_courses(db, now);
    engine
        .with_db(&engine.owner_of(&caller), list)
        .await
        .map(Json)
}

async fn show_followed(
    State(engine): State<Engine>,
    caller: Caller,
) -> Result<Json<Vec<FollowedCourse>>> {
    let now = engine.now();
    let list = move |db: &OwnerDb| list_followed(db, now);
    engine
        .with_db(&engine.owner_of(&caller), list)
        .await
        .map(Json)
}

async fn save_choice(
    State(engine): State<Engine>,
    caller: Caller,
    Input(choices): Input<Vec<CourseChoice>>,
) -> Result<()> {
    let now = engine.now();
    let choose = move |db: &OwnerDb| choose_courses(db, choices, now);
    engine.with_db(&engine.owner_of(&caller), choose).await
}

/// `older`: those that Canvas lists as completed.
#[derive(Deserialize, TS)]
#[serde(deny_unknown_fields)]
#[ts(export)]
struct ReadCourses {
    older: bool,
}

async fn read_courses(
    State(engine): State<Engine>,
    caller: Caller,
    Input(read): Input<ReadCourses>,
) -> Result<Json<CoursesRead>> {
    let state = if read.older {
        CourseState::Completed
    } else {
        CourseState::Active
    };
    let owner = engine.owner_of(&caller);
    engine.read_courses(&owner, state).await.map(Json)
}
