use engine::app::Engine;
use support::make_test_app::TestFolder;

#[tokio::test]
async fn data_is_still_there_after_the_app_was_closed_and_opened() {
    let folder = TestFolder::new();
    let first = Engine::open(folder.path()).unwrap();
    first
        .tick("2026-10-06T12:00:00Z".parse().unwrap())
        .await
        .unwrap();
    drop(first);

    let second = Engine::open(folder.path()).unwrap();
    assert_eq!(
        second.read_last_tick().await.unwrap().as_deref(),
        Some("2026-10-06T12:00:00Z")
    );
}
