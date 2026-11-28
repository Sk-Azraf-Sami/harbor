use harbor_app::SessionService;
use harbor_testkit::{session, FakeSessionStore};

#[test]
fn recent_puts_newest_first() {
    let store = FakeSessionStore::new(vec![session("old", 10), session("new", 20)]);
    let ids: Vec<_> = SessionService::new(store)
        .recent()
        .unwrap()
        .into_iter()
        .map(|s| s.id.0)
        .collect();
    assert_eq!(ids, ["new", "old"]);
}
