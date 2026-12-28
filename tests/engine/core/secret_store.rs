use engine::core::errors::ErrorCode;
use engine::core::owner_db::OwnerDb;
use engine::core::secret::Secret;
use engine::core::secret_store::{
    MissingSecret, delete_secret, list_missing_secrets, read_secret, save_secret,
};
use jiff::Timestamp;
use keyring_core::{Entry, Error, mock};
use serde_json::json;
use support::make_test_app::{RunningApp, TestApp, make_test_app};

const NAME: &str = "canvas_token";
const LABEL: &str = "Canvas token";

async fn make_app() -> RunningApp {
    make_test_app(TestApp {
        now: "2026-10-06T12:00:00Z",
        owners: &["ana", "ben"],
    })
    .await
}

fn save(value: &str) -> impl FnOnce(&OwnerDb) -> engine::core::errors::Result<()> + use<> {
    let secret = Secret::new(value);
    let now: Timestamp = "2026-10-06T12:00:00Z".parse().unwrap();
    move |db| save_secret(db, NAME, LABEL, &secret, now)
}

async fn read(app: &RunningApp, owner: &str) -> Option<String> {
    let secret = app.db(owner, |db| read_secret(db, NAME)).await;
    secret.map(|secret| secret.reveal().to_owned())
}

/// The entry itself, as another program could change it.
fn find_entry(app: &RunningApp, owner: &str) -> Entry {
    Entry::new(app.owner(owner).as_str(), NAME).unwrap()
}

fn fail_next_call(app: &RunningApp, owner: &str) {
    let entry = find_entry(app, owner);
    let credential: &mock::Cred = entry.as_any().downcast_ref().unwrap();
    credential.set_error(Error::NoStorageAccess("made up".into()));
}

async fn list_names(app: &RunningApp, owner: &str) -> Vec<String> {
    let sql = "SELECT name || ', ' || label || ', ' || saved_at FROM secret_name WHERE owner_id = :owner_id";
    app.db(owner, move |db| db.all(sql, json!({}))).await
}

#[tokio::test]
async fn a_secret_comes_back_and_only_its_name_is_in_the_database() {
    let app = make_app().await;
    app.db("ana", save("made-up-token-1")).await;
    assert_eq!(read(&app, "ana").await.as_deref(), Some("made-up-token-1"));
    assert_eq!(
        list_names(&app, "ana").await,
        ["canvas_token, Canvas token, 2026-10-06T12:00:00Z"]
    );
    assert_eq!(app.db("ana", list_missing_secrets).await, []);

    app.db("ana", save("made-up-token-2")).await;
    assert_eq!(read(&app, "ana").await.as_deref(), Some("made-up-token-2"));
    assert_eq!(list_names(&app, "ana").await.len(), 1);
}

#[tokio::test]
async fn two_owners_have_a_secret_with_the_same_name() {
    let app = make_app().await;
    app.db("ana", save("made-up-of-ana")).await;
    assert_eq!(read(&app, "ben").await, None);
    app.db("ben", save("made-up-of-ben")).await;
    assert_eq!(read(&app, "ana").await.as_deref(), Some("made-up-of-ana"));

    app.db("ana", |db| delete_secret(db, NAME)).await;
    assert_eq!(read(&app, "ana").await, None);
    assert_eq!(read(&app, "ben").await.as_deref(), Some("made-up-of-ben"));
}

#[tokio::test]
async fn a_missing_entry_is_a_normal_answer_and_is_listed_with_its_label() {
    let app = make_app().await;
    app.db("ana", save("made-up-token")).await;
    find_entry(&app, "ana").delete_credential().unwrap();

    assert_eq!(read(&app, "ana").await, None);
    let missing = app.db("ana", list_missing_secrets).await;
    let expected = MissingSecret {
        name: NAME.into(),
        label: LABEL.into(),
    };
    assert_eq!(missing, [expected]);
    assert_eq!(app.db("ben", list_missing_secrets).await, []);
}

#[tokio::test]
async fn a_deleted_secret_is_neither_there_nor_missing() {
    let app = make_app().await;
    app.db("ana", save("made-up-token")).await;
    app.db("ana", |db| delete_secret(db, NAME)).await;
    assert_eq!(read(&app, "ana").await, None);
    assert_eq!(app.db("ana", list_missing_secrets).await, []);
    // Again, and also one whose entry is already gone.
    app.db("ana", |db| delete_secret(db, NAME)).await;
}

#[tokio::test]
async fn a_store_that_fails_is_an_error_and_never_looks_like_a_missing_secret() {
    let app = make_app().await;
    fail_next_call(&app, "ana");
    let error = app.try_db("ana", save("made-up-token")).await.unwrap_err();
    assert!(error.message.contains("Windows"), "{}", error.message);
    assert!(error.describe_cause().contains("made up"), "{error:?}");
    assert_eq!(list_names(&app, "ana").await, [""; 0]);

    app.db("ana", save("made-up-token")).await;
    fail_next_call(&app, "ana");
    assert!(app.try_db("ana", |db| read_secret(db, NAME)).await.is_err());
    fail_next_call(&app, "ana");
    assert!(app.try_db("ana", list_missing_secrets).await.is_err());
    fail_next_call(&app, "ana");
    assert!(
        app.try_db("ana", |db| delete_secret(db, NAME))
            .await
            .is_err()
    );
    // Still known, so it can be tried again.
    assert_eq!(list_names(&app, "ana").await.len(), 1);
    assert_eq!(read(&app, "ana").await.as_deref(), Some("made-up-token"));
}

#[tokio::test]
async fn a_secret_over_2560_bytes_is_refused_with_words() {
    let app = make_app().await;
    app.db("ana", save(&"a".repeat(2560))).await;
    for too_long in ["b".repeat(2561), "é".repeat(1281)] {
        let error = app.try_db("ana", save(&too_long)).await.unwrap_err();
        assert_eq!(error.code, ErrorCode::BadRequest);
        assert!(error.message.contains("too long"), "{}", error.message);
    }
    assert_eq!(read(&app, "ana").await.unwrap(), "a".repeat(2560));
}

#[tokio::test]
async fn if_the_name_can_not_be_written_the_store_is_as_before() {
    let app = make_app().await;
    app.db("ana", save("made-up-old")).await;
    app.open_raw()
        .execute_batch(
            "CREATE TRIGGER refuse BEFORE INSERT ON secret_name
             BEGIN SELECT RAISE(ABORT, 'on purpose'); END;",
        )
        .unwrap();

    assert!(app.try_db("ana", save("made-up-new")).await.is_err());
    assert_eq!(read(&app, "ana").await.as_deref(), Some("made-up-old"));
    assert!(app.try_db("ben", save("made-up-new")).await.is_err());
    assert_eq!(read(&app, "ben").await, None);
}

#[tokio::test]
async fn an_entry_that_is_no_text_is_an_error_without_its_content() {
    let app = make_app().await;
    find_entry(&app, "ana").set_secret(b"private\xff").unwrap();
    let error = app.try_db("ana", |db| read_secret(db, NAME)).await;
    let text = format!("{:?}", error.unwrap_err());
    assert!(
        !text.contains("private") && !text.contains("112, 114"),
        "{text}"
    );
}

#[tokio::test]
async fn a_secret_is_refused_inside_a_transaction() {
    let app = make_app().await;
    app.db("ana", save("made-up-token-1")).await;
    let error = app
        .try_db("ana", |db| db.transaction(|| save("made-up-token-2")(db)))
        .await
        .unwrap_err();
    assert_eq!(error.code, ErrorCode::Internal);
    assert!(error.describe_cause().contains("transaction"));
    assert_eq!(read(&app, "ana").await.as_deref(), Some("made-up-token-1"));
}

#[tokio::test]
async fn deleting_a_secret_is_refused_inside_a_transaction() {
    let app = make_app().await;
    app.db("ana", save("made-up-token")).await;
    let error = app
        .try_db("ana", |db| db.transaction(|| delete_secret(db, NAME)))
        .await
        .unwrap_err();
    assert_eq!(error.code, ErrorCode::Internal);
    assert!(error.describe_cause().contains("transaction"));
    assert_eq!(read(&app, "ana").await.as_deref(), Some("made-up-token"));
    assert_eq!(list_names(&app, "ana").await.len(), 1);
}
