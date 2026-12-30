use std::fs;
use std::path::Path;

use fl_model::{AudioCue, CueKind, NewCue, Show};
use fl_store::{
    Paths, ShowDoc, adopt_show, delete_show, is_show, keep_media, load_show, save_portable,
    save_show, shelf,
};

fn paths(dir: &Path) -> Paths {
    Paths::under(dir).with_shelf()
}

fn put(paths: &Paths, name: &str) -> std::path::PathBuf {
    let doc = ShowDoc::new(Show::new(name));
    let file = paths.draft_file(&doc.id).unwrap();
    save_show(&file, &doc, 0).unwrap();
    file
}

#[test]
fn n5_each_show_has_a_folder_of_its_own() {
    let dir = tempfile::tempdir().unwrap();
    let paths = paths(dir.path());
    assert_eq!(shelf(&paths), []);
    let winter = put(&paths, "Winter");
    let summer = put(&paths, "Summer");
    assert_ne!(winter.parent(), summer.parent());
    // What is not a show, or cannot be read, does not hide the others.
    fs::create_dir(paths.shows().join("empty")).unwrap();
    fs::write(paths.shows().join("loose.txt"), "x").unwrap();
    let shows = shelf(&paths);
    let mut names: Vec<&str> = shows.iter().map(|show| show.name.as_str()).collect();
    names.sort_unstable();
    assert_eq!(names, ["Summer", "Winter"]);
    assert!(shows.iter().any(|show| show.path == winter));
}

#[test]
fn s8_the_shows_of_earlier_versions_are_where_they_were() {
    let dir = tempfile::tempdir().unwrap();
    for paths in [paths(dir.path()), Paths::under(dir.path())] {
        let new = put(&paths, "Winter");
        assert!(new.extension().unwrap() == "fshow" && is_show(&new));
        let doc = ShowDoc::new(Show::new("Summer"));
        let file = paths.draft_file(&doc.id).unwrap();
        let old = file.with_extension("fauste-live");
        save_show(&old, &doc, 0).unwrap();
        assert!(is_show(&old));
        assert_eq!(paths.draft_file(&doc.id).unwrap(), old);
    }
    assert_eq!(shelf(&paths(dir.path())).len(), 2);
    assert!(!is_show(Path::new("a.json")) && !is_show(Path::new("fshow")));
}

#[test]
fn n5_an_audio_file_is_kept_once() {
    let dir = tempfile::tempdir().unwrap();
    let media = dir.path().join("show/media");
    let bring = |content: &str| {
        let file = dir.path().join("rain.wav");
        fs::write(&file, content).unwrap();
        file
    };
    let first = keep_media(&bring("one"), &media).unwrap();
    assert_eq!(first, media.join("rain.wav"));
    assert!(!dir.path().join("rain.wav").exists());
    let again = keep_media(&bring("one"), &media).unwrap();
    assert_eq!(again, first);
    let other = keep_media(&bring("two"), &media).unwrap();
    assert_eq!(other, media.join("rain (2).wav"));
    assert_eq!(fs::read_to_string(&first).unwrap(), "one");
    assert_eq!(fs::read_dir(&media).unwrap().count(), 2);
}

#[test]
fn n6_a_show_with_its_media_is_brought() {
    let dir = tempfile::tempdir().unwrap();
    let paths = paths(dir.path());
    let rain = dir.path().join("rain.wav");
    fs::write(&rain, "rain").unwrap();
    let mut show = Show::new("Winter");
    let audio = AudioCue::new(rain, &show);
    show.push(NewCue::new("Rain", CueKind::Audio(audio)));
    let place = dir.path().join("usb");
    fs::create_dir(&place).unwrap();
    let made = save_portable(&ShowDoc::new(show), &place, |_, _| true).unwrap();
    let brought = adopt_show(made.show.parent().unwrap(), &paths).unwrap();
    assert!(brought.starts_with(paths.shows()));
    let opened = load_show(&brought, 0).unwrap();
    let file = opened.doc.show.cues[0].file().unwrap().clone();
    assert!(file.starts_with(brought.parent().unwrap()));
    assert_eq!(fs::read_to_string(file).unwrap(), "rain");
    // A folder without a show stays where it is.
    let other = dir.path().join("other");
    fs::create_dir(&other).unwrap();
    assert!(adopt_show(&other, &paths).is_err());
    assert!(other.exists());
    assert_eq!(shelf(&paths).len(), 1);
}

#[test]
fn n5_only_a_show_of_the_shelf_is_deleted() {
    let dir = tempfile::tempdir().unwrap();
    let paths = paths(dir.path());
    let winter = put(&paths, "Winter");
    let summer = put(&paths, "Summer");
    let outside = dir.path().join("mine/show.fshow");
    fs::create_dir(dir.path().join("mine")).unwrap();
    fs::write(&outside, "x").unwrap();
    assert!(delete_show(&outside, &paths).is_err());
    assert!(delete_show(&paths.shows().join("x.fshow"), &paths).is_err());
    let sly = paths.shows().join("../mine/show.fshow");
    assert!(delete_show(&sly, &paths).is_err());
    assert!(outside.exists());
    delete_show(&winter, &paths).unwrap();
    assert!(!winter.parent().unwrap().exists());
    assert!(summer.exists());
}
