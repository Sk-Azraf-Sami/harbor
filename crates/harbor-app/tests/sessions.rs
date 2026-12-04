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

#[test]
fn search_returns_matching_sessions_newest_first() {
    let hits = service().search("prompt in", false).unwrap();
    let ids: Vec<_> = hits.iter().map(|h| h.session_id.0.as_str()).collect();
    assert_eq!(ids, ["new", "old"]);
    assert_eq!(service().search("in old", false).unwrap().len(), 1);
    assert!(service()
        .search("nothing like this", false)
        .unwrap()
        .is_empty());
}

#[test]
fn renaming_replaces_the_title_until_it_is_cleared() {
    let service = service();
    let id = SessionId("old".into());
    service.rename(&id, "  My name  ").unwrap();
    let renamed = service.find("project", &id).unwrap();
    assert_eq!(renamed.details.title.as_deref(), Some("My name"));
    assert!(renamed.renamed);

    service.rename(&id, "   ").unwrap();
    let cleared = service.find("project", &id).unwrap();
    assert_eq!(cleared.details.title, None);
    assert!(!cleared.renamed);
}

#[test]
fn archiving_marks_only_that_session() {
    let service = service();
    service
        .set_archived(&SessionId("new".into()), true)
        .unwrap();
    let archived: Vec<_> = service
        .recent()
        .unwrap()
        .into_iter()
        .map(|s| s.archived)
        .collect();
    assert_eq!(archived, [true, false]);
}

#[test]
fn folders_need_a_real_name_and_hold_sessions() {
    let service = service();
    assert!(service.create_folder("   ").is_err());
    assert!(service.create_folder(&"x".repeat(61)).is_err());

    let folder = service.create_folder("  Client work ").unwrap();
    assert_eq!(folder.name, "Client work");
    let id = SessionId("old".into());
    service.move_to_folder(&id, Some(folder.id)).unwrap();
    assert_eq!(
        service.find("project", &id).unwrap().folder_id,
        Some(folder.id)
    );

    service.delete_folder(folder.id).unwrap();
    assert_eq!(service.find("project", &id).unwrap().folder_id, None);
}

#[test]
fn a_session_in_use_cannot_be_deleted() {
    let service = service();
    let id = SessionId("new".into());
    assert!(matches!(
        service.files_to_delete("project", &id, 20 + 30),
        Err(harbor_app::AppError::InUse)
    ));
    let files = service.files_to_delete("project", &id, 20 + 500).unwrap();
    assert_eq!(files.len(), 1);
}
