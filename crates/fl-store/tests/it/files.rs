use std::fs;
use std::path::{Path, PathBuf};

use fl_model::{AudioCue, CueKind, NewCue, NewScene};
use fl_model::{Config, CueId, DeviceRef, Mode, Patch, Route};
use fl_store::{
    OpenError, Paths, Session, backup_path, load_audio_folder, load_config, load_patch,
    load_session, load_show, save_audio_folder, save_config, save_patch, save_session, save_show,
};
use serde_json::{Value, json};

use crate::doc;

fn change(path: &Path, change: impl FnOnce(&mut Value)) {
    let mut value: Value = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
    change(&mut value);
    fs::write(path, serde_json::to_vec(&value).unwrap()).unwrap();
}

#[test]
fn a_show_comes_back_as_it_was() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("new folder/show.fauste-live");
    let doc = doc(&[
        &dir.path().join("new folder/a.wav"),
        &dir.path().join("other/ñ.wav"),
    ]);
    save_show(&path, &doc, 3).unwrap();
    let opened = load_show(&path, 3).unwrap();
    assert_eq!(opened.doc, doc);
    assert!(opened.warnings.is_empty() && opened.backup.is_none());
    assert!(!backup_path(&path, 1).exists());
}

#[test]
fn s1_a_newer_version_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("show");
    save_show(&path, &doc(&[]), 3).unwrap();
    save_show(&path, &doc(&[]), 3).unwrap();
    change(&path, |file| file["schema_version"] = json!(99));
    let before = fs::read(&path).unwrap();
    // Not even an older backup: the operator would edit an old show.
    assert_eq!(load_show(&path, 3), Err(OpenError::TooNew(99)));
    assert_eq!(fs::read(&path).unwrap(), before);
}

#[test]
fn s2_paths_under_the_folder_travel_with_it() {
    let dir = tempfile::tempdir().unwrap();
    let old = dir.path().join("old");
    let mut doc = doc(&[&old.join("sounds").join("a.wav")]);
    let horn = AudioCue::new(old.join("horn.wav"), &doc.show);
    let horn = NewCue::new("horn", CueKind::Audio(horn));
    doc.show.insert_button(0, horn, String::new());
    save_show(&old.join("show"), &doc, 0).unwrap();
    let text = fs::read_to_string(old.join("show")).unwrap();
    assert!(text.contains("\"sounds/a.wav\""), "{text}");
    let new = dir.path().join("new");
    fs::rename(&old, &new).unwrap();
    let opened = load_show(&new.join("show"), 0).unwrap();
    let file = opened.doc.show.cues[0].file().unwrap();
    assert_eq!(*file, new.join("sounds").join("a.wav"));
    let button = &opened.doc.show.panel[0];
    assert_eq!(*button.cue.file().unwrap(), new.join("horn.wav"));
}

#[test]
fn s2_other_paths_are_absolute() {
    let dir = tempfile::tempdir().unwrap();
    let other = dir.path().join("elsewhere").join("a.wav");
    let path = dir.path().join("shows").join("show");
    save_show(&path, &doc(&[&other]), 0).unwrap();
    let opened = load_show(&path, 0).unwrap();
    assert_eq!(*opened.doc.show.cues[0].file().unwrap(), other);
}

#[test]
fn s3_the_last_versions_are_kept() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("show");
    let mut doc = doc(&[]);
    for n in 0..5 {
        doc.show.name = n.to_string();
        save_show(&path, &doc, 3).unwrap();
        save_show(&path, &doc, 3).unwrap(); // nothing new: no backup
    }
    let name = |path: PathBuf| load_show(&path, 0).unwrap().doc.show.name;
    assert_eq!(name(path.clone()), "4");
    assert_eq!(name(backup_path(&path, 1)), "3");
    assert_eq!(name(backup_path(&path, 3)), "1");
    assert!(!backup_path(&path, 4).exists());
}

#[test]
fn s5_a_damaged_file_opens_the_newest_good_backup() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("show");
    let mut doc = doc(&[&dir.path().join("a.wav")]);
    for name in ["one", "two", "three"] {
        doc.show.name = name.into();
        save_show(&path, &doc, 3).unwrap();
    }
    fs::write(&path, b"{ \"schema_version\": 1, ").unwrap();
    fs::write(backup_path(&path, 1), b"").unwrap();
    let opened = load_show(&path, 3).unwrap();
    assert_eq!(opened.backup, Some(2));
    assert_eq!(opened.doc.show.name, "one");
    assert_eq!(
        *opened.doc.show.cues[0].file().unwrap(),
        dir.path().join("a.wav")
    );
    // The damaged file is kept aside: saving will replace it.
    let aside = dir.path().join("show.damaged1");
    assert_eq!(fs::read(aside).unwrap(), fs::read(&path).unwrap());
}

#[test]
fn a_file_that_vanished_opens_its_backup() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("show");
    let mut doc = doc(&[]);
    save_show(&path, &doc, 3).unwrap();
    doc.show.name = "new".into();
    save_show(&path, &doc, 3).unwrap();
    fs::remove_file(&path).unwrap();
    assert_eq!(load_show(&path, 3).unwrap().backup, Some(1));
    assert_eq!(
        load_show(&dir.path().join("no"), 3),
        Err(OpenError::Missing)
    );
}

#[test]
fn s5_a_damaged_value_takes_its_default() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("show");
    save_show(&path, &doc(&[Path::new("/a.wav"), Path::new("/b.wav")]), 0).unwrap();
    change(&path, |file| {
        let cue = &mut file["show"]["cues"][1];
        cue["name"] = json!(7);
        cue["colour"] = json!("not a colour");
        cue["unknown"] = json!(true);
    });
    let opened = load_show(&path, 0).unwrap();
    assert_eq!(opened.warnings.len(), 2, "{:?}", opened.warnings);
    assert_eq!(opened.doc.show.cues[1].name, "");
    assert_eq!(opened.doc.show.cues[0].name, "Music");
    // What sounds is never guessed.
    change(&path, |file| file["show"]["cues"][1]["kind"] = json!(null));
    assert!(matches!(load_show(&path, 0), Err(OpenError::Damaged(_))));
}

#[test]
fn s5_damaged_scenes_do_not_lose_the_show() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("show");
    // `/a.wav` has no drive on Windows, and would not come back the same.
    let mut doc = doc(&[&dir.path().join("a.wav"), &dir.path().join("b.wav")]);
    for (index, name) in [(0, "One"), (2, "Two"), (4, "Three")] {
        let scene = NewScene {
            number: "1".into(),
            name: name.into(),
            depth: 0,
        };
        doc.show.insert_scene(index, scene);
    }
    save_show(&path, &doc, 0).unwrap();
    assert_eq!(load_show(&path, 0).unwrap().doc, doc);

    change(&path, |file| {
        let id = file["show"]["cues"][0]["id"].clone();
        let scenes = &mut file["show"]["scenes"];
        scenes[0]["id"] = id;
        scenes[0]["at"] = json!(99);
        scenes[1]["name"] = json!(7);
        scenes[2]["depth"] = json!(9);
    });
    let opened = load_show(&path, 0).unwrap();
    assert_eq!(opened.warnings.len(), 1, "{:?}", opened.warnings);
    let show = opened.doc.show;
    assert_eq!(show.cues, doc.show.cues);
    let names: Vec<_> = show.scenes.iter().map(|s| (&*s.name, s.depth)).collect();
    assert_eq!(names, [("Three", 0), ("One", 0)]);
    assert_eq!(show.rows().count(), 4);
    assert!(show.cue(fl_model::CueId(show.scenes[1].id.0)).is_none());

    // From before there were scenes, or beyond repair.
    for bad in [json!(null), json!("x")] {
        change(&path, |file| file["show"]["scenes"] = bad);
        let opened = load_show(&path, 0).unwrap();
        assert_eq!(
            (opened.doc.show.cues.len(), opened.doc.show.scenes.len()),
            (2, 0)
        );
    }
    change(&path, |file| {
        file["show"].as_object_mut().unwrap().remove("scenes");
    });
    assert_eq!(load_show(&path, 0).unwrap().warnings, Vec::<String>::new());
}

#[test]
fn a_show_with_repeated_ids_is_damaged() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("show");
    save_show(&path, &doc(&[Path::new("/a.wav"), Path::new("/b.wav")]), 0).unwrap();
    change(&path, |file| {
        let id = file["show"]["cues"][0]["id"].clone();
        file["show"]["cues"][1]["id"] = id;
    });
    assert!(matches!(load_show(&path, 0), Err(OpenError::Damaged(_))));
    save_show(&path, &doc(&[]), 0).unwrap();
    change(&path, |file| file["show"]["outputs"] = json!([]));
    assert!(matches!(load_show(&path, 0), Err(OpenError::Damaged(_))));
}

#[test]
fn any_file_is_read_without_a_crash() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("show");
    save_show(&path, &doc(&[Path::new("/a.wav")]), 0).unwrap();
    let good = fs::read(&path).unwrap();
    for i in 0..good.len() {
        let mut bad = good.clone();
        bad[i] = bad[i].wrapping_add(1);
        fs::write(&path, &bad).unwrap();
        let _ = load_show(&path, 0);
        fs::write(&path, &good[..i]).unwrap();
        assert!(load_show(&path, 0).is_err());
    }
}

#[cfg(target_os = "linux")]
#[test]
fn a_name_that_is_not_unicode_survives() {
    use std::os::unix::ffi::OsStringExt;
    let dir = tempfile::tempdir().unwrap();
    let name = std::ffi::OsString::from_vec(b"caf\xe9.wav".to_vec());
    let doc = doc(&[&Path::new("/other").join(&name), &dir.path().join(&name)]);
    let path = dir.path().join("show");
    save_show(&path, &doc, 0).unwrap();
    assert_eq!(load_show(&path, 0).unwrap().doc, doc);
    let paths = Paths::under(dir.path());
    let session = Session {
        show: Some(dir.path().join(&name)),
        standby: None,
        ..Session::default()
    };
    save_session(&paths, &session).unwrap();
    assert_eq!(load_session(&paths), session);
}

#[test]
fn a_show_id_never_leaves_its_folder() {
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths::under(dir.path());
    assert_eq!(paths.patch_file("../../etc/passwd"), None);
    let path = dir.path().join("show");
    let doc = doc(&[]);
    save_show(&path, &doc, 0).unwrap();
    assert!(paths.patch_file(&doc.id).is_some());
    change(&path, |file| file["id"] = json!("../session"));
    let opened = load_show(&path, 0).unwrap();
    assert!(paths.patch_file(&opened.doc.id).is_some(), "a new id");
}

#[test]
fn the_patch_and_the_session_come_back() {
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths::under(dir.path());
    let doc = doc(&[]);
    let mut patch = Patch::default();
    let route = Route {
        device: fl_model::DeviceRef {
            backend: "alsa".into(),
            device: "hw:0".into(),
        },
        channels: vec![2, 3],
    };
    patch.set(doc.show.outputs[0].id, Some(route));
    save_patch(&paths, &doc.id, &patch).unwrap();
    assert_eq!(load_patch(&paths, &doc.id), patch);
    let session = Session {
        show: Some("/a/show".into()),
        standby: Some(CueId(4)),
        mode: Mode::Show,
        ..Session::default()
    };
    save_session(&paths, &session).unwrap();
    assert_eq!(load_session(&paths), session);
    // One of a version that had no modes.
    fs::write(paths.session_file(), br#"{ "standby": 4 }"#).unwrap();
    let old = load_session(&paths);
    assert_eq!((old.standby, old.mode), (Some(CueId(4)), Mode::Rehearsal));
    fs::write(paths.session_file(), b"[").unwrap();
    assert_eq!(load_session(&paths), Session::default());
}

#[test]
fn the_last_audio_folder_comes_back_while_it_is_there() {
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths::under(dir.path());
    assert_eq!(load_audio_folder(&paths), None);
    let folder = dir.path().join("Música");
    fs::create_dir(&folder).unwrap();
    save_audio_folder(&paths, &folder).unwrap();
    assert_eq!(load_audio_folder(&paths), Some(folder.clone()));
    fs::remove_dir(&folder).unwrap();
    assert_eq!(load_audio_folder(&paths), None);
    fs::write(paths.audio_folder_file(), b"[").unwrap();
    assert_eq!(load_audio_folder(&paths), None);
}

#[test]
fn a_bad_configuration_value_leaves_the_others() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.json");
    assert_eq!(load_config(&path), (Config::default(), vec![]));
    let text = r#"{ "go": { "min_interval_ms": 500 }, "stop": 3, "new": 1,
        "engine": { "max_voices": "many", "declick_ms": 99999999999 } }"#;
    fs::write(&path, text).unwrap();
    let (config, warnings) = load_config(&path);
    assert_eq!(config.go.min_interval_ms, 500);
    assert_eq!(config.engine.max_voices, 64);
    assert!(config.engine.declick_ms < 1000, "in its range");
    assert_eq!(warnings.len(), 4, "{warnings:?}");
    fs::write(&path, "nothing").unwrap();
    let (config, warnings) = load_config(&path);
    assert_eq!((config, warnings.len()), (Config::default(), 1));
}

#[test]
fn s6_the_home_moves_everything() {
    let home = Path::new("/home/x/live");
    let paths = Paths::under(home);
    for path in [
        paths.config_file(),
        paths.session_file(),
        paths.lock_file(),
        paths.logs,
    ] {
        assert!(path.starts_with(home));
    }
}

#[test]
fn r59_the_headphones_are_kept_and_damaged_ones_are_not_used() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.json");
    let mut config = Config::default();
    config.listen.route = Some(Route {
        device: DeviceRef {
            backend: "test".into(),
            device: "phones".into(),
        },
        channels: vec![2, 3],
    });
    config.go.min_interval_ms = 500;
    save_config(&path, &config).unwrap();
    assert_eq!(load_config(&path), (config.clone(), vec![]));
    change(&path, |file| {
        file["listen"]["route"]["channels"] = json!("both");
    });
    let (loaded, warnings) = load_config(&path);
    assert_eq!(loaded.listen.route, None);
    assert_eq!(loaded.go, config.go, "the others stay");
    assert_eq!(warnings, ["listen.route: it cannot be used"]);
}

#[test]
fn a_saved_configuration_comes_back() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config").join("config.json");
    let mut config = Config::default();
    config.interface.language = "es-ES".into();
    config.interface.keys.go = "G".into();
    config.go.min_interval_ms = 0;
    save_config(&path, &config).unwrap();
    assert_eq!(load_config(&path), (config, vec![]));
    change(&path, |file| {
        file["interface"]["keys"]["go"] = json!(7);
        file["interface"]["keys"]["next"] = json!("N");
    });
    let (config, warnings) = load_config(&path);
    assert_eq!(warnings.len(), 1, "{warnings:?}");
    let keys = &config.interface.keys;
    assert_eq!((keys.go.as_str(), keys.next.as_str()), ("Space", "N"));
}
