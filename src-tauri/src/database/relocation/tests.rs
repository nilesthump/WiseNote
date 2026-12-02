use super::*;
use crate::models::{Preferences, ReportKey};
use std::sync::mpsc;
use std::time::SystemTime;

fn note(store: &Store, id: i64) -> Result<(), StorageError> {
    store.connection.execute(
        "INSERT INTO journal_entry(entry_date,id,title,body) VALUES ('2024-05-15',?1,'示例','已交付')",
        [id],
    )?;
    Ok(())
}

fn count(store: &Store) -> Result<i64, StorageError> {
    Ok(store
        .connection
        .query_row("SELECT count(*) FROM journal_entry", [], |r| r.get(0))?)
}

#[test]
fn move_captures_wal_and_serializes_report_completion_and_later_writes() {
    let old = tempfile::tempdir().unwrap();
    let volume = tempfile::tempdir_in(env!("CARGO_MANIFEST_DIR")).unwrap();
    let target = volume.path().join("跨盘 目标");
    let db = Database::new(old.path().into());
    let key = ReportKey {
        kind: "day".into(),
        period_start: "2024-05-15".into(),
    };
    let materials = db.with_store(|store| {
        store.connection.execute_batch("PRAGMA journal_mode=WAL; PRAGMA wal_autocheckpoint=0")?;
        note(store, 1)?;
        store.connection.execute_batch("INSERT INTO schedule(name,starts_at,ends_at,description,counts_as_output) VALUES ('排期',1,2,'',0)")?;
        let data = store.report_materials(&key, key.period_start.parse().unwrap(), &Preferences::default(), SystemTime::now())?;
        store.save_report(&key, &data, "<p>原稿</p>")?;
        Ok(data)
    }).unwrap();
    assert!(
        old.path()
            .join("wisenote.sqlite3-wal")
            .metadata()
            .unwrap()
            .len()
            > 0
    );
    std::thread::scope(|scope| {
        let (published, start) = mpsc::channel();
        let (saving, attempted) = mpsc::channel();
        let db_ref = &db;
        let key_ref = &key;
        let job = scope.spawn(move || {
            start.recv().unwrap();
            saving.send(()).unwrap();
            db_ref
                .with_store(|store| store.save_report(key_ref, &materials, "<p>修订</p>"))
                .unwrap()
        });
        db.switch_directory(&target, |path| {
            assert!(path.join(DATABASE).exists());
            published.send(()).unwrap();
            attempted.recv().unwrap();
            Ok(())
        })
        .unwrap();
        assert_eq!(job.join().unwrap(), 2);
    });
    db.with_store(|store| note(store, 2)).unwrap();
    assert_eq!(
        db.switch_directory(&target.join("."), |_| panic!("同一目录不应写配置"))
            .unwrap(),
        db.directory()
    );
    drop(db);
    let copy = Store::open_existing(&old.path().join(DATABASE)).unwrap();
    assert_eq!(count(&copy).unwrap(), 1);
    assert_eq!(copy.report_revision(&key).unwrap(), Some(1));
    let reopened = Database::load(old.path().into(), || Ok(Some(target.clone()))).unwrap();
    reopened
        .with_store(|store| {
            assert_eq!(count(store)?, 2);
            assert_eq!(store.get_schedule(1)?.name, "排期");
            assert_eq!(store.read_report(&key)?.unwrap().html, "<p>修订</p>");
            Ok(())
        })
        .unwrap();
}

#[test]
fn conflicts_sidecars_and_config_commit_failure_preserve_source_and_foreign_files() {
    let old = tempfile::tempdir().unwrap();
    let target = tempfile::tempdir().unwrap();
    let db = Database::new(old.path().into());
    db.with_store(|s| note(s, 1)).unwrap();
    for name in [
        DATABASE,
        "wisenote.sqlite3-wal",
        "wisenote.sqlite3-shm",
        "wisenote.sqlite3-journal",
    ] {
        let foreign = target.path().join(name);
        fs::write(&foreign, b"fixture").unwrap();
        assert!(
            db.switch_directory(target.path(), |_| panic!())
                .unwrap_err()
                .message
                .contains(name)
        );
        assert_eq!(fs::read(&foreign).unwrap(), b"fixture");
        fs::remove_file(foreign).unwrap();
    }
    let blocked = target.path().join("非目录");
    fs::write(&blocked, b"fixture").unwrap();
    assert!(
        db.switch_directory(&blocked.join("子目录"), |_| panic!())
            .is_err()
    );
    assert!(
        db.switch_directory(target.path(), |path| {
            assert!(path.join(DATABASE).is_file());
            Err(error("filesystem", "配置写入失败"))
        })
        .is_err()
    );
    assert!(!target.path().join(DATABASE).exists());
    assert!(!old.path().join(PENDING).exists());
    assert_eq!(db.directory(), canonical(old.path()).unwrap());
    assert_eq!(db.with_store(|s| count(s)).unwrap(), 1);
    db.switch_directory(target.path(), |_| Ok(())).unwrap();
}

#[test]
fn restart_resolves_partial_copy_publication_and_committed_path() {
    for phase in ["copying", "published", "offline", "foreign", "committed"] {
        let old = tempfile::tempdir().unwrap();
        let target = tempfile::tempdir().unwrap();
        let db = Database::new(old.path().into());
        db.with_store(|s| note(s, 1)).unwrap();
        let mut pending = PendingSwitch {
            directory: canonical(target.path()).unwrap(),
            stage: format!(".wisenote-switch-{}", "x".repeat(24)),
            digest: None,
        };
        let stage = target.path().join(&pending.stage);
        let published = target.path().join(DATABASE);
        let record = old.path().join(PENDING);
        pending.record(&record).unwrap();
        if phase == "copying" {
            fs::write(&stage, b"incomplete snapshot").unwrap();
        } else {
            db.with_store(|s| pending.snapshot(&s.connection, &stage))
                .unwrap();
            pending.digest = Some(digest(&mut File::open(&stage).unwrap()).unwrap());
            pending.record(&record).unwrap();
            fs::rename(&stage, &published).unwrap();
            if phase == "foreign" {
                fs::write(&published, b"external file").unwrap();
            }
        }
        drop(db);
        let disconnected = target.path().with_extension("offline");
        if phase == "offline" {
            fs::rename(target.path(), &disconnected).unwrap();
        }
        let selected = (phase == "committed").then(|| target.path().to_owned());
        let reopened = Database::load(old.path().into(), || Ok(selected)).unwrap();
        assert_eq!(reopened.with_store(|s| count(s)).unwrap(), 1);
        if phase == "offline" {
            assert!(record.exists());
            fs::rename(&disconnected, target.path()).unwrap();
            reopened
                .switch_directory(target.path(), |_| Ok(()))
                .unwrap();
            assert!(!record.exists());
            continue;
        }
        assert!(!record.exists());
        assert!(!stage.exists());
        match phase {
            "foreign" => assert_eq!(fs::read(published).unwrap(), b"external file"),
            "committed" => assert_eq!(reopened.directory(), pending.directory),
            _ => {
                assert!(!published.exists());
                reopened
                    .switch_directory(target.path(), |_| Ok(()))
                    .unwrap();
            }
        }
    }
}

#[test]
fn startup_excludes_other_writers_and_never_recreates_an_offline_database() {
    let old = tempfile::tempdir().unwrap();
    let target = tempfile::tempdir().unwrap();
    let db = Database::new(old.path().into());
    assert!(
        Database::load(old.path().into(), || panic!(
            "second process read stale configuration"
        ))
        .is_err()
    );
    db.switch_directory(target.path(), |_| Ok(())).unwrap();
    drop(db);
    let file = target.path().join(DATABASE);
    let offline = target.path().join("disconnected");
    fs::rename(&file, &offline).unwrap();
    let open = || Database::load(old.path().into(), || Ok(Some(target.path().into())));
    assert!(open().err().unwrap().message.contains(DATABASE));
    assert!(!file.exists());
    fs::rename(&offline, &file).unwrap();
    assert!(open().is_ok());
    fs::remove_file(old.path().join(DATABASE)).unwrap();
    assert!(Database::load(old.path().into(), || Ok(None)).is_err());
    assert!(!old.path().join(DATABASE).exists());
}
