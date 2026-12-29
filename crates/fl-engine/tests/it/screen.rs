//! What is projected, and the silence of a video (spec of phase 9).

use std::path::Path;
use std::process::Command as Program;

use fl_engine::director::{Happened, Playing};
use fl_engine::reader;
use fl_model::{Command, CueId, CueKind, NewCue, Picture, StillCue};

use crate::support::{RATE, Rig, indexed_wav, sample};

fn seen(rig: &mut Rig, cue: CueId) {
    let at = rig.show.position(cue).unwrap();
    let cue = std::sync::Arc::make_mut(&mut rig.show.cues[at]);
    if let CueKind::Audio(audio) = &mut cue.kind {
        audio.picture = Some(Picture::default());
    }
}

fn still(rig: &mut Rig) -> CueId {
    let still = StillCue {
        file: Some("a.png".into()),
        ..StillCue::default()
    };
    rig.show.push(NewCue::new("", CueKind::Still(still)))
}

#[test]
fn r116_the_screen_says_where_the_sound_is() {
    let mut rig = Rig::new();
    let picture = still(&mut rig);
    let video = rig.cue(RATE as usize);
    seen(&mut rig, video);
    rig.cue(800);
    let mut run = rig.start();
    let screen = run.state().screen;
    assert_eq!((screen.shown, screen.next), (None, vec![picture, video]));
    run.go();
    let screen = run.state().screen;
    assert_eq!(screen.shown.unwrap().cue, picture);
    assert_eq!(screen.next, [video]);
    run.go();
    run.left(50);
    let playing = |run: &crate::support::Running| -> Playing {
        let shown = run.director.state(run.now).screen.shown.unwrap();
        assert_eq!(shown.cue, video);
        shown.video.unwrap()
    };
    let half = playing(&run);
    assert!((half.secs - 0.5).abs() < 0.02 && !half.paused, "{half:?}");
    run.apply(Command::PauseAll);
    run.left(60);
    let paused = playing(&run);
    assert!(paused.paused && paused.secs < 0.8);
    run.left(100);
    assert_eq!(playing(&run), paused, "it waits with the sound");
    run.apply(Command::ResumeAll);
    run.left(100);
    assert_eq!(run.state().screen.shown, None);
    let records: Vec<_> = run
        .director
        .take_records()
        .into_iter()
        .map(|r| r.what)
        .collect();
    let seen = |what: &Happened| matches!(what, Happened::Shows(_) | Happened::Dark);
    let seen: Vec<_> = records.into_iter().filter(seen).collect();
    let expected = [
        Happened::Shows(picture),
        Happened::Shows(video),
        Happened::Dark,
    ];
    assert_eq!(seen, expected);
}

#[test]
fn r116_a_loop_is_told_while_it_repeats() {
    let mut rig = Rig::new();
    let video = rig.cue(RATE as usize);
    seen(&mut rig, video);
    let cue = std::sync::Arc::make_mut(&mut rig.show.cues[0]);
    if let CueKind::Audio(audio) = &mut cue.kind {
        audio.part.looped = Some(fl_model::Loop {
            from_ms: 200,
            to_ms: 400,
            times: None,
        });
    }
    let mut run = rig.start();
    run.go();
    run.left(65);
    let playing = |run: &crate::support::Running| {
        let shown = run.director.state(run.now).screen.shown;
        shown.unwrap().video.unwrap()
    };
    assert_eq!(playing(&run).looped, Some((0.2, 0.4)));
    assert!((0.2..0.4).contains(&playing(&run).secs));
    run.apply(Command::LeaveLoop(video));
    run.left(1);
    assert_eq!(playing(&run).looped, None, "it does not go back again");
}

/// Makes a file with `ffmpeg`, if it is here.
fn make(folder: &Path, name: &str, args: &[&str]) -> Option<std::path::PathBuf> {
    let Some(tools) = fl_video::find() else {
        assert!(std::env::var_os("FAUSTE_LIVE_NEEDS_FFMPEG").is_none());
        return None;
    };
    let file = folder.join(name);
    let made = Program::new(tools.ffmpeg)
        .args(["-v", "error", "-y"])
        .args(args)
        .arg(&file)
        .status();
    assert!(made.unwrap().success());
    Some(file)
}

const RED: &str = "color=red:s=64x48:r=25:d=1";

#[test]
fn r116_a_video_without_sound_is_silence_as_long_as_it() {
    let mut rig = Rig::new();
    let args = ["-f", "lavfi", "-i", RED, "-c:v", "mpeg4"];
    let Some(file) = make(rig.dir.path(), "a.mp4", &args) else {
        return;
    };
    assert!((reader::look(&file).unwrap().secs.unwrap() - 1.0).abs() < 0.05);
    let video = rig.cue_of(file);
    seen(&mut rig, video);
    let mut run = rig.start();
    run.go();
    assert!(run.left(90).iter().all(|value| *value == 0.0));
    assert_eq!(run.state().voices.len(), 1);
    run.left(20);
    assert_eq!(run.state().voices.len(), 0);
}

#[test]
fn r116_the_picture_may_be_longer_than_the_sound() {
    let mut rig = Rig::new();
    let sound = indexed_wav(rig.dir.path(), "a.wav", RATE, RATE as usize / 2);
    let sound = sound.to_str().unwrap();
    let args = [
        "-f",
        "lavfi",
        "-i",
        RED,
        "-i",
        sound,
        "-c:v",
        "mpeg4",
        "-c:a",
        "pcm_s16le",
    ];
    let Some(file) = make(rig.dir.path(), "a.mkv", &args) else {
        return;
    };
    let video = rig.cue_of(file);
    seen(&mut rig, video);
    let mut run = rig.start();
    run.go();
    let heard = run.left(80);
    assert!(heard.contains(&sample(100)) && heard.contains(&sample(3900)));
    assert!(heard[4200..].iter().all(|value| *value == 0.0));
    assert_eq!(run.state().voices.len(), 1, "its picture goes on");
    run.apply(Command::Seek {
        cue: video,
        secs: 0.8,
    });
    run.left(5);
    let at = run.state().voices[0].position_secs;
    assert!((0.8..0.9).contains(&at), "{at}");
    run.left(30);
    assert_eq!(run.state().voices.len(), 0);
}
