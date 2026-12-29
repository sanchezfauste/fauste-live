//! The whole engine with its threads, on a device that runs in real time.

use std::sync::Arc;
use std::time::{Duration, Instant};

use fc_backends::NullBackend;
use fl_engine::director::{Director, EngineNotice, Setup};
use fl_engine::engine::{Engine, Message};
use fl_engine::reader::Readers;
use fl_model::{Command, Config, DeviceRef, Edit, Live, Media, Notice, Patch, Show};

use crate::support::{RATE, Rig};

/// Waits for something that the threads do, for a time that no machine
/// needs.
fn until(engine: &Engine, what: &str, done: impl Fn(&Engine) -> bool) {
    let limit = Instant::now() + Duration::from_secs(20);
    while !done(engine) {
        assert!(engine.is_running(), "the director died");
        assert!(Instant::now() < limit, "{what}: {:?}", engine.view().state);
        std::thread::sleep(Duration::from_millis(2));
    }
}

fn spawn(show: Show, mut config: Config) -> Engine {
    config.output.buffer_frames = 256;
    let backend = NullBackend;
    let device = fc_backends::AudioBackend::default_device(&backend).unwrap();
    let id = fc_backends::AudioBackend::id(&backend).0;
    let setup = Setup {
        live: Live::new(show, None),
        patch: Patch::default(),
        config,
        backends: vec![Arc::new(backend)],
        default_device: Some(DeviceRef {
            backend: id,
            device: device.0,
        }),
        readers: Readers::spawn().unwrap(),
        clock: Box::new(|| fl_model::Wall { day: 0, ms: 0 }),
        messages: None,
        threads: true,
    };
    Engine::spawn(Director::new(setup, Instant::now())).unwrap()
}

#[test]
fn a_show_runs_on_its_threads() {
    let mut rig = Rig::new();
    let cue = rig.cue(RATE as usize * 3);
    rig.cue(RATE as usize / 4);
    let engine = spawn(rig.show.clone(), rig.config.clone());
    until(&engine, "ready", |e| {
        e.view().state.media.iter().all(|(_, m)| *m == Media::Ready)
    });
    engine.command(Command::Go { repeat: false });
    until(&engine, "sounds", |e| {
        let state = e.view().state;
        state.last_go.is_some() && state.voices.first().is_some_and(|v| v.position_secs > 0.2)
    });
    let go = engine.view().state.last_go.unwrap();
    assert!(go.to_render > Duration::ZERO && go.to_render >= go.to_director);
    engine.command(Command::Go { repeat: false });
    until(&engine, "both", |e| e.view().state.voices.len() == 2);
    until(&engine, "one ends", |e| e.view().state.voices.len() == 1);
    assert_eq!(engine.view().state.voices[0].cue, cue);
    assert_eq!(engine.view().state.starved, 0);
    engine.command(Command::Panic);
    until(&engine, "silence", |e| e.view().state.voices.is_empty());
    let notices = engine.notices();
    assert!(notices.is_empty(), "nothing to tell: {notices:?}");
}

#[test]
fn the_view_follows_the_show_and_shares_it_while_it_does_not_change() {
    let engine = spawn(Show::new("One"), Config::default());
    let before = engine.view();
    engine.send(Message::Select(None));
    engine.command(Command::Edit(Edit::Rename("Two".into())));
    until(&engine, "renamed", |e| e.view().show.name == "Two");
    let after = engine.view();
    assert!(Arc::ptr_eq(&before.patch, &after.patch));
    engine.command(Command::Go { repeat: false });
    until(&engine, "told", |e| {
        e.notices().contains(&EngineNotice::Show(Notice::EndOfList))
    });
    assert!(Arc::ptr_eq(&after.show, &engine.view().show));
}

#[test]
fn dropping_the_engine_ends_it_while_it_sounds() {
    let mut rig = Rig::new();
    rig.cue(RATE as usize * 3);
    let engine = spawn(rig.show.clone(), rig.config.clone());
    until(&engine, "ready", |e| {
        e.view().state.media[0].1 == Media::Ready
    });
    engine.command(Command::Go { repeat: false });
    drop(engine);
}
