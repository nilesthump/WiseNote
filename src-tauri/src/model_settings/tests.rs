use super::*;
#[cfg(windows)]
use std::path::Path;

fn profile(name: &str, key: &str) -> NewModelProfile {
    NewModelProfile {
        name: name.into(),
        base_url: " https://example.test/proxy/v1/chat/completions/ ".into(),
        model: " model-a ".into(),
        api_key: key.into(),
    }
}

fn renamed(id: i64) -> ModelProfileUpdate {
    ModelProfileUpdate {
        id,
        name: " renamed ".into(),
        base_url: "https://example.test/b/".into(),
        model: " next ".into(),
    }
}

#[test]
fn endpoint_prefix_preserves_authority_and_matches_only_complete_path_segments() {
    for (input, expected) in [
        ("https://chat/completions/", "https://chat/completions"),
        ("http://[::1]:8080/", "http://[::1]:8080"),
        (
            "https://host/proxy%2Fv1/chat/completions/",
            "https://host/proxy%2Fv1",
        ),
        (
            "https://host/chat/completions-beta/",
            "https://host/chat/completions-beta",
        ),
        (
            "https://host/chat/completions/v1",
            "https://host/chat/completions/v1",
        ),
        (
            "https://host/chat/completions/chat/completions",
            "https://host",
        ),
    ] {
        assert_eq!(base_url(input).unwrap(), expected);
        assert_eq!(base_url(expected).unwrap(), expected);
    }
}

#[test]
fn invalid_changes_leave_existing_metadata_and_selection_intact() {
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(&dir.path().join("db")).unwrap();
    store.create_profile(profile("current", "")).unwrap();
    store.select_profile(1).unwrap();
    for invalid in [
        "",
        "ftp://example.com/v1",
        "example.com/v1",
        "https://example.com/v1?key=sample",
        "https://user:password@example.com/v1",
        "https://example.com/v1#fragment",
    ] {
        let mut update = renamed(1);
        update.base_url = invalid.into();
        assert!(store.update_profile(update).is_err());
    }
    assert!(store.create_profile(profile("bad", " ")).is_err());
    assert!(store.update_profile(renamed(123)).is_err());
    assert!(store.select_profile(123).is_err());
    assert!(store.delete_profile(123).is_err());
    let profiles = store.profiles().unwrap();
    assert_eq!(profiles.len(), 1);
    let current = &profiles[0];
    assert!(current.selected);
    assert_eq!(current.display_name, "current");
    assert_eq!(current.base_url, "https://example.test/proxy/v1");
    assert_eq!(current.model, "model-a");
}

#[test]
fn explicit_selection_and_deletion_survive_reopen() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("db");
    {
        let mut store = Store::open(&path).unwrap();
        store.create_profile(profile("", "")).unwrap();
        let view = store.profiles().unwrap().pop().unwrap();
        assert_eq!(view.display_name, view.base_url);
        assert_eq!(view.key_status, "missing");
        assert!(!view.selected);
        assert!(store.model_config().is_err());
        store.select_profile(view.id).unwrap();
        store.create_profile(profile("B", "")).unwrap();
        assert!(store.profiles().unwrap()[0].selected);
    }
    let mut store = Store::open(&path).unwrap();
    assert!(store.model_config().unwrap().api_key.is_empty());
    // The unique constraint also protects writers outside the application.
    assert!(
        store
            .connection
            .execute("UPDATE api_key SET selected = 1 WHERE id = 2", [])
            .is_err()
    );
    store.select_profile(2).unwrap();
    store.delete_profile(1).unwrap();
    let remaining = store.profiles().unwrap();
    assert_eq!(remaining.len(), 1);
    assert_eq!(remaining[0].name, "B");
    assert!(remaining[0].selected);
    store.create_profile(profile("C", "")).unwrap();
    store.delete_profile(2).unwrap();
    drop(store);
    let store = Store::open(&path).unwrap();
    let remaining = store.profiles().unwrap();
    assert_eq!(remaining.len(), 1);
    assert!(!remaining[0].selected);
    assert_eq!(
        store.model_config().err().unwrap().message,
        "请先选择或新增模型配置"
    );
    store.delete_profile(remaining[0].id).unwrap();
    drop(store);
    assert!(Store::open(&path).unwrap().profiles().unwrap().is_empty());
}

#[cfg(windows)]
#[test]
fn dpapi_keys_remain_write_only_through_rename_corruption_and_rotation() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("db");
    let mut store = Store::open(&path).unwrap();
    let key = "sk-abcd-test-only-placeholder";
    store.create_profile(profile("", key)).unwrap();
    let original = store.profiles().unwrap().pop().unwrap();
    assert_eq!(original.display_name, "sk-abcd...");
    assert_eq!(original.key_status, "ready");
    let cipher_for = |path: &Path, id: i64| -> String {
        let db = rusqlite::Connection::open(path).unwrap();
        db.query_row(
            "SELECT api_key_dpapi FROM api_key WHERE id = ?1",
            [id],
            |row| row.get(0),
        )
        .unwrap()
    };
    let cipher = cipher_for(&path, original.id);
    assert!(!cipher.contains(key));
    store.select_profile(original.id).unwrap();
    store.update_profile(renamed(original.id)).unwrap();
    assert!(cipher == cipher_for(&path, original.id));
    drop(store);
    let mut store = Store::open(&path).unwrap();
    let saved = store.model_config().unwrap();
    assert!(saved.api_key == key);
    assert_eq!(saved.base_url, "https://example.test/b");
    assert_eq!(saved.model, "next");
    let summary = store.profiles().unwrap().pop().unwrap();
    assert_eq!(summary.display_name, "renamed");
    let serialized = serde_json::to_string(&summary).unwrap();
    assert!(!serialized.contains(key));
    assert!(!serialized.contains(&cipher));
    for broken in ["not-base64!", "ZGFtYWdlZA=="] {
        store
            .connection
            .execute(
                "UPDATE api_key SET api_key_dpapi = ?1 WHERE id = ?2",
                params![broken, original.id],
            )
            .unwrap();
        assert_eq!(store.model_config().err().unwrap().source, "DPAPI");
        assert_eq!(store.profiles().unwrap()[0].key_status, "unreadable");
    }
    let short = "short";
    store.create_profile(profile("", short)).unwrap();
    let replacement = store.profiles().unwrap().pop().unwrap();
    assert_eq!(replacement.display_name, "••••");
    assert!(!replacement.selected);
    store.select_profile(replacement.id).unwrap();
    store.delete_profile(original.id).unwrap();
    assert!(store.model_config().unwrap().api_key == short);
}
