//! A made-up source with one course, and what a sync has left behind for it.
use engine::core::owner_db::make_id;
use engine::sources::import_records::{Batch, import_records};
use rules::ids::Id;
use rules::sources::records::{AssignmentPayload, Payload, RecordInput, RecordKind};
use serde_json::json;

use crate::make_test_app::RunningApp;

#[derive(Debug, Clone)]
pub struct PlantedCourse {
    pub source_id: Id,
    pub course_id: Id,
}

/// `kind` is one of `source`, like `canvas_api` or `calendar_link`.
pub async fn plant_course(app: &RunningApp, owner: &str, kind: &str) -> PlantedCourse {
    let planted = PlantedCourse {
        source_id: make_id(),
        course_id: make_id(),
    };
    let row = json!({ "id": planted.source_id, "kind": kind, "now": app.engine.now() });
    let course =
        json!({ "id": planted.course_id, "source": planted.source_id, "now": app.engine.now() });
    app.db(owner, move |db| {
        db.run(
            "INSERT INTO source (owner_id, id, kind, label, created_at)
             VALUES (:owner_id, :id, :kind, 'Made-up school', :now)",
            row,
        )?;
        db.run(
            "INSERT INTO course (owner_id, id, source_id, external_id, name, short_name, color, first_seen_at)
             VALUES (:owner_id, :id, :source, '101', 'BIO 101', 'Bio', 1, :now)",
            course,
        )
    })
    .await;
    planted
}

/// As a calendar link gives it: a title and a date.
pub fn make_record(external_id: &str, title: &str) -> RecordInput {
    RecordInput {
        external_id: external_id.into(),
        title: title.into(),
        web_url: None,
        due_at: Some("2026-10-09T03:59:00Z".parse().expect("a moment")),
        payload: Payload::Assignment(AssignmentPayload::default()),
    }
}

/// At least one row in every table of the Canvas connection.
pub async fn plant_sync(app: &RunningApp, owner: &str) -> PlantedCourse {
    let planted = plant_course(app, owner, "canvas_api").await;
    let run_id = make_id();
    let (now, course) = (app.engine.now(), planted.clone());
    app.db(owner, move |db| {
        let ids = json!({ "id": make_id(), "source": course.source_id, "now": now });
        db.run(
            "INSERT INTO connection (owner_id, id, source_id, kind, base_url, canvas_user_id, last_ok_at)
             VALUES (:owner_id, :id, :source, 'token', 'https://school.example', '7', :now)",
            ids,
        )?;
        let run = json!({ "id": run_id, "source": course.source_id, "now": now });
        db.run(
            "INSERT INTO sync_run (owner_id, id, source_id, started_at, finished_at, outcome)
             VALUES (:owner_id, :id, :source, :now, :now, 'ok')",
            run,
        )?;
        let part = json!({ "run": run_id, "course": course.course_id, "now": now });
        db.run(
            "INSERT INTO sync_part (owner_id, run_id, course_id, kind, outcome, finished_at)
             VALUES (:owner_id, :run, :course, 'assignment', 'ok', :now)",
            part,
        )?;
        let batch = Batch {
            source_id: course.source_id,
            course_id: Some(course.course_id),
            kind: RecordKind::Assignment,
            records: vec![make_record("1", "Essay")],
            is_complete: true,
            run_id: Some(run_id),
        };
        import_records(db, batch, now)
    })
    .await;
    planted
}
