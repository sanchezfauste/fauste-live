use std::fs;
use std::time::{Duration, Instant};

use fl_model::{Config, CueId, Mode};
use fl_store::{Paths, SaveEvent, Saver, Session, backup_path, load_session, load_show};

use crate::doc;

fn config(debounce: u32) -> Config {
    let mut config = Config::default();
    config.store.save_debounce_ms = debounce;
    config
}

#[test]
fn many_edits_are_one_write() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("show");
    let saver = Saver::spawn(Paths::under(dir.path()), &config(300)).unwrap();
    let mut doc = doc(&[]);
    for n in 0..100 {
        doc.show.name = n.to_string();
        saver.show(path.clone(), doc.clone());
    }
    let event = saver.events().recv_timeout(Duration::from_secs(20));
    assert_eq!(event, Ok(SaveEvent::Saved(path.clone())));
    assert_eq!(load_show(&path, 0).unwrap().doc.show.name, "99");
    assert!(!backup_path(&path, 1).exists());
}

#[test]
fn edits_that_never_stop_are_saved_too() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("show");
    let saver = Saver::spawn(Paths::under(dir.path()), &config(100)).unwrap();
    let limit = Instant::now() + Duration::from_secs(20);
    let mut doc = doc(&[]);
    while saver.events().is_empty() {
        assert!(Instant::now() < limit);
        doc.show.name.push('a');
        saver.show(path.clone(), doc.clone());
        std::thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn a_flush_writes_at_once() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("show");
    let saver = Saver::spawn(Paths::under(dir.path()), &config(60_000)).unwrap();
    saver.show(path.clone(), doc(&[]));
    saver.flusher().unwrap().flush();
    assert!(path.exists());
}

#[test]
fn finish_writes_what_is_pending() {
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths::under(dir.path());
    let saver = Saver::spawn(paths.clone(), &config(60_000)).unwrap();
    let path = dir.path().join("show");
    saver.show(path.clone(), doc(&[]));
    let session = Session {
        show: Some(path.clone()),
        standby: Some(CueId(3)),
        mode: Mode::Show,
        ..Session::default()
    };
    saver.session(session.clone());
    assert_eq!(saver.finish(), [SaveEvent::Saved(path.clone())]);
    assert!(path.exists());
    assert_eq!(load_session(&paths), session);
}

#[test]
fn s4_a_file_that_cannot_be_written_leaves_a_copy_and_is_tried_again() {
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths::under(dir.path());
    // A file where the folder should be.
    let blocked = dir.path().join("folder");
    fs::write(&blocked, b"").unwrap();
    let path = blocked.join("show");
    let saver = Saver::spawn(paths.clone(), &config(0)).unwrap();
    let doc = doc(&[]);
    saver.show(path.clone(), doc.clone());
    let event = saver
        .events()
        .recv_timeout(Duration::from_secs(20))
        .unwrap();
    let SaveEvent::Failed { copy, .. } = event else {
        panic!("{event:?}")
    };
    let copy = copy.expect("a copy");
    assert_eq!(copy, paths.rescue_file(&doc.id).unwrap());
    assert_eq!(load_show(&copy, 0).unwrap().doc, doc);
    fs::remove_file(&blocked).unwrap();
    assert_eq!(saver.finish(), [SaveEvent::Saved(path.clone())]);
    assert!(path.exists());
}
