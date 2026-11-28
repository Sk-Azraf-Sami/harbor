use harbor_app::SessionService;
use harbor_domain::SessionId;
use harbor_testkit::{session, FakeMarks, FakeSessionStore};

fn service() -> SessionService<FakeSessionStore, FakeMarks> {
    let store = FakeSessionStore::new(vec![session("old", 10), session("new", 20)]);
    SessionService::new(store, FakeMarks::default())
}

#[test]
fn recent_puts_newest_first() {
    let ids: Vec<_> = service()
        .recent()
        .unwrap()
        .into_iter()
        .map(|s| s.id.0)
        .collect();
    assert_eq!(ids, ["new", "old"]);
}

#[test]
fn pinning_marks_only_that_session() {
    let service = service();
    service.set_pinned(&SessionId("old".into()), true).unwrap();
    let pinned: Vec<_> = service
        .recent()
        .unwrap()
        .into_iter()
        .map(|s| (s.id.0, s.pinned))
        .collect();
    assert_eq!(
        pinned,
        [("new".to_string(), false), ("old".to_string(), true)]
    );
}
