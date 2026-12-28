use std::cell::Cell;
use std::fs;
use std::path::{Path, PathBuf};

use fl_model::{AudioCue, CueKind, NewCue, Show};
use fl_store::{CopyError, ShowDoc, load_show, save_portable};

fn doc(files: &[PathBuf]) -> ShowDoc {
    let mut show = Show::new("Winter: act 1");
    for file in files {
        let audio = AudioCue::new(file.clone(), &show);
        show.push(NewCue::new("", CueKind::Audio(audio)));
    }
    ShowDoc::new(show)
}

fn file(folder: &Path, name: &str, content: &str) -> PathBuf {
    let path = folder.join(name);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(&path, content).unwrap();
    path
}

fn all_files(show: &Show) -> Vec<PathBuf> {
    show.all_cues().filter_map(|c| c.file().cloned()).collect()
}

#[test]
fn s7_the_folder_works_after_it_is_moved() {
    let dir = tempfile::tempdir().unwrap();
    let from = dir.path().join("music");
    let a = file(&from, "one/rain.wav", "first");
    let b = file(&from, "two/Rain.wav", "second");
    let c = file(&from, "door.wav", "door");
    let mut doc = doc(&[a.clone(), b, a]);
    let audio = AudioCue::new(c, &doc.show);
    doc.show
        .insert_button(0, NewCue::new("", CueKind::Audio(audio)), String::new());
    let to = dir.path().join("usb");
    fs::create_dir(&to).unwrap();
    let last = Cell::new((0, 0));
    let done = save_portable(&doc, &to, |done, total| {
        last.set((done, total));
        true
    })
    .unwrap();
    assert_eq!(last.get(), (15, 15), "each file once");
    assert!(done.missing.is_empty());
    assert_eq!(done.show.parent(), Some(&*to.join("Winter- act 1")));

    // The rest of the computer is not there.
    let other = dir.path().join("other");
    fs::rename(&to, &other).unwrap();
    fs::remove_dir_all(&from).unwrap();
    let show = other
        .join("Winter- act 1")
        .join(done.show.file_name().unwrap());
    let opened = load_show(&show, 0).unwrap();
    assert_eq!(opened.doc.id, doc.id, "with its outputs of this computer");
    let read = |path: &PathBuf| fs::read_to_string(path).unwrap();
    let content: Vec<String> = all_files(&opened.doc.show).iter().map(read).collect();
    assert_eq!(content, ["first", "second", "first", "door"]);
}

#[test]
fn s7_what_was_there_is_never_written_over() {
    let dir = tempfile::tempdir().unwrap();
    let a = file(dir.path(), "a.wav", "a");
    let kept = file(dir.path(), "Winter- act 1/notes.txt", "mine");
    let doc = doc(&[a]);
    let first = save_portable(&doc, dir.path(), |_, _| true).unwrap();
    let second = save_portable(&doc, dir.path(), |_, _| true).unwrap();
    assert_ne!(first.show, second.show);
    assert_eq!(fs::read_to_string(&kept).unwrap(), "mine");
    assert_eq!(fs::read_dir(kept.parent().unwrap()).unwrap().count(), 1);
}

#[test]
fn s7_a_missing_file_is_said_and_the_rest_is_copied() {
    let dir = tempfile::tempdir().unwrap();
    let a = file(dir.path(), "a.wav", "a");
    let gone = dir.path().join("gone.wav");
    let done = save_portable(&doc(&[gone.clone(), a]), dir.path(), |_, _| true).unwrap();
    assert_eq!(done.missing, [gone]);
    let opened = load_show(&done.show, 0).unwrap();
    let files = all_files(&opened.doc.show);
    // It works as soon as it is put with the others.
    assert_eq!(files[0].parent(), files[1].parent());
    assert!(!files[0].exists() && files[1].exists());
}

#[test]
fn s7_stopped_it_leaves_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let files = [file(dir.path(), "a", "aaaa"), file(dir.path(), "b", "bbbb")];
    let to = dir.path().join("to");
    fs::create_dir(&to).unwrap();
    let stopped = save_portable(&doc(&files), &to, |done, _| done < 4);
    assert_eq!(stopped, Err(CopyError::Stopped));
    assert_eq!(fs::read_dir(&to).unwrap().count(), 0);
    let nowhere = save_portable(&doc(&files), &dir.path().join("none"), |_, _| true);
    assert!(matches!(nowhere, Err(CopyError::Io(_))));
}

#[test]
fn s7_names_are_good_on_every_system() {
    let dir = tempfile::tempdir().unwrap();
    let doc = doc(&["/x/con.wav", "/x/a?b.wav", "/x/dot.", "/x/A?B.wav"].map(PathBuf::from));
    let done = save_portable(&doc, dir.path(), |_, _| true).unwrap();
    assert_eq!(done.missing.len(), 4);
    let opened = load_show(&done.show, 0).unwrap();
    let names: Vec<String> = all_files(&opened.doc.show)
        .iter()
        .map(|file| file.file_name().unwrap().to_string_lossy().into_owned())
        .collect();
    assert_eq!(names, ["_con.wav", "a-b.wav", "dot", "A-B (2).wav"]);
}
