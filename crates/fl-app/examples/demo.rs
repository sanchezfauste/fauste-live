//! Makes the invented show of the pictures of the guide, with its sounds, in
//! a folder that is then `FAUSTE_LIVE_HOME`: `demo <folder> <language>`.
#![allow(clippy::unwrap_used, clippy::indexing_slicing)]

use std::path::{Path, PathBuf};

use fl_model::{
    AudioCue, Colour, Config, CueId, CueKind, Curve, DeviceRef, Edit, FadeCue, GroupCue, Layout,
    Level, Live, NewCue, NewScene, OutputId, Patch, Place, Route, Show, StillCue, StopCue,
    StopTarget, Then,
};
use fl_store::{Paths, Session, ShowDoc, save_config, save_patch, save_session, save_show};

const RATE: u32 = 16_000;

/// How loud a sound is at a moment, from 0 to 1, by its time and length.
type Contour = fn(f64, f64) -> f64;

/// A file of `secs`, with silence at both sides.
fn sound(folder: &Path, name: &str, secs: f64, contour: Contour) -> PathBuf {
    let path = folder.join(format!("{name}.wav"));
    let spec = hound::WavSpec {
        channels: 2,
        sample_rate: RATE,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };
    let mut writer = hound::WavWriter::create(&path, spec).unwrap();
    let mut noise = 0x2545_f491_4f6c_dd1d_u64;
    let mut smooth = [0.0_f64; 2];
    for frame in 0..(secs * f64::from(RATE)) as u32 {
        let at = f64::from(frame) / f64::from(RATE);
        let (from, to) = (0.3, secs - 0.4);
        let loud = match at > from && at < to {
            true => contour(at - from, to - from).clamp(0.0, 1.0),
            false => 0.0,
        };
        for side in &mut smooth {
            noise ^= noise << 13;
            noise ^= noise >> 7;
            noise ^= noise << 17;
            let white = noise as f64 / u64::MAX as f64 * 2.0 - 1.0;
            *side += (white - *side) * 0.35;
            let sample = (*side * 1.6 * loud).clamp(-0.98, 0.98);
            writer.write_sample((sample * 32_767.0) as i16).unwrap();
        }
    }
    writer.finalize().unwrap();
    path
}

fn swell(at: f64, secs: f64) -> f64 {
    let whole = (at / secs * std::f64::consts::PI).sin().powf(0.4);
    let phrase = 0.55 + 0.35 * (at * 0.31).sin() + 0.1 * (at * 2.3).sin();
    let beat = 0.75 + 0.25 * (-(at * 1.8).fract() * 4.0).exp();
    whole * phrase * beat
}

fn rain(at: f64, secs: f64) -> f64 {
    let edges = (at / 8.0).min((secs - at) / 8.0).min(1.0);
    edges * (0.34 + 0.06 * (at * 0.9).sin() + 0.04 * (at * 5.1).sin())
}

fn ring(at: f64, _: f64) -> f64 {
    let turn = at % 3.0;
    if turn < 0.9 || (1.2..2.1).contains(&turn) {
        0.7
    } else {
        0.02
    }
}

fn steps(at: f64, secs: f64) -> f64 {
    (-(at * 1.7).fract() * 9.0).exp() * (0.4 + 0.5 * at / secs)
}

fn thunder(at: f64, _: f64) -> f64 {
    let again = if at > 3.2 {
        0.6 * (-(at - 3.2) * 0.9).exp()
    } else {
        0.0
    };
    (at * 6.0).min(1.0) * (-at * 0.7).exp() + again
}

/// Trunks in the mist.
fn forest(folder: &Path, name: &str) -> PathBuf {
    let path = folder.join(format!("{name}.png"));
    let picture = image::RgbImage::from_fn(960, 540, |x, y| {
        let trunk = (f64::from(x) * 0.05).sin() + (f64::from(x) * 0.013).cos();
        let light = if trunk > 0.9 {
            20.0
        } else {
            150.0 - f64::from(y) * 0.2
        };
        image::Rgb([
            (light * 0.5) as u8,
            (light * 0.8) as u8,
            (light * 0.7) as u8,
        ])
    });
    picture.save(&path).unwrap();
    path
}

struct Words {
    show: &'static str,
    outputs: [&'static str; 2],
    scenes: [&'static str; 3],
    notes: &'static str,
    names: [&'static str; 13],
    pages: [&'static str; 2],
}

const ENGLISH: Words = Words {
    show: "The Winter Play",
    outputs: ["Main", "Effects"],
    scenes: ["The arrival", "The storm", "The ball"],
    notes: "When Anna closes the window",
    names: [
        "Doors open",
        "Footsteps",
        "Storm of effects",
        "Overture",
        "Rain",
        "Storm begins",
        "Rain down",
        "Distant thunder",
        "Silence",
        "Waltz",
        "Telephone",
        "Doorbell",
        "Forest",
    ],
    pages: ["House", "Weather"],
};

const SPANISH: Words = Words {
    show: "La obra de invierno",
    outputs: ["Principal", "Efectos"],
    scenes: ["La llegada", "La tormenta", "El baile"],
    notes: "Cuando Ana cierra la ventana",
    names: [
        "Puertas abiertas",
        "Pasos",
        "Tormenta de efectos",
        "Obertura",
        "Lluvia",
        "Empieza la tormenta",
        "Baja la lluvia",
        "Trueno lejano",
        "Silencio",
        "Vals",
        "Teléfono",
        "Timbre",
        "Bosque",
    ],
    pages: ["Casa", "Tiempo"],
};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let (home, language) = (PathBuf::from(&args[1]), args[2].as_str());
    let words = if language.starts_with("es") {
        SPANISH
    } else {
        ENGLISH
    };
    let audio = home.join("audio");
    std::fs::create_dir_all(&audio).unwrap();

    let mut show = Show::new(words.show);
    let main = show.outputs[0].id;
    words.outputs[0].clone_into(&mut show.outputs[0].name);
    show.add_output(words.outputs[1], Layout::Stereo);
    let effects = show.outputs[1].id;
    let sounds: [(usize, f64, Contour, OutputId, Option<Colour>); 9] = [
        (0, 48.0, swell, main, None),
        (1, 12.0, steps, effects, None),
        (3, 200.0, swell, main, None),
        (4, 150.0, rain, main, Some(Colour::Blue)),
        (5, 45.0, thunder, effects, Some(Colour::Orange)),
        (7, 9.0, thunder, effects, Some(Colour::Orange)),
        (9, 184.0, swell, main, None),
        (10, 16.0, ring, effects, None),
        (11, 5.0, ring, effects, None),
    ];
    let make = |show: &Show, which: usize| {
        let (name, secs, contour, output, colour) = sounds
            .iter()
            .find(|sound| sound.0 == which)
            .copied()
            .unwrap();
        let mut cue = AudioCue::new(sound(&audio, words.names[name], secs, contour), show);
        cue.sends[0].output = output;
        let mut cue = NewCue::new(words.names[name], CueKind::Audio(cue));
        cue.colour = colour;
        cue
    };
    let scene = |show: &mut Show, n: usize| {
        show.insert_scene(
            usize::MAX,
            NewScene {
                number: (n + 1).to_string(),
                name: words.scenes[n].to_owned(),
                depth: 0,
            },
        );
    };
    let push = |show: &mut Show, number: &str, mut cue: NewCue| -> CueId {
        number.clone_into(&mut cue.number);
        show.push(cue)
    };
    scene(&mut show, 0);
    let cue = make(&show, 0);
    push(&mut show, "1.1", cue);
    let cue = make(&show, 1);
    push(&mut show, "1.2", cue);
    scene(&mut show, 1);
    let still = StillCue {
        file: Some(forest(&home, words.names[12])),
        fade_ms: 3000,
        ..StillCue::default()
    };
    let mut cue = NewCue::new(words.names[12], CueKind::Still(still));
    cue.then = Then::Continue { after_ms: 0 };
    let first = push(&mut show, "2.1", cue);
    let mut cue = make(&show, 3);
    cue.then = Then::Continue { after_ms: 20_000 };
    push(&mut show, "2.2", cue);
    let mut cue = make(&show, 4);
    cue.wait_ms = 1500;
    let rain = push(&mut show, "2.3", cue);
    let group = CueKind::Group(GroupCue::default());
    let group = push(&mut show, "2.4", NewCue::new(words.names[2], group));
    let mut cue = make(&show, 5);
    words.notes.clone_into(&mut cue.notes);
    "2.5".clone_into(&mut cue.number);
    show.insert_into(group, usize::MAX, cue);
    let mut cue = make(&show, 7);
    cue.wait_ms = 4000;
    "2.6".clone_into(&mut cue.number);
    show.insert_into(group, usize::MAX, cue);
    let fade = FadeCue {
        target: rain,
        level: Some(Level::new(-18.0)),
        sends: Vec::new(),
        duration_ms: 5000,
        curve: Curve::EqualPower,
        stop_target: false,
    };
    let mut cue = NewCue::new(words.names[6], CueKind::Fade(fade));
    cue.colour = Some(Colour::Blue);
    push(&mut show, "2.7", cue);
    let stop = CueKind::Stop(StopCue {
        target: StopTarget::All,
        fade_ms: 2000,
    });
    push(&mut show, "2.8", NewCue::new(words.names[8], stop));
    scene(&mut show, 2);
    let cue = make(&show, 9);
    push(&mut show, "3.1", cue);

    let mut live = Live::new(show, None);
    let config = {
        let mut config = Config::default();
        language.clone_into(&mut config.interface.language);
        config.projection.place = Place::Window;
        config
    };
    let mut edit = |edit: Edit| {
        live.apply(fl_model::Command::Edit(edit), Default::default(), &config);
        live.show().clone()
    };
    let [house, weather] = words.pages;
    let buttons = [
        (10, "T", Colour::Blue, house),
        (11, "D", Colour::Blue, house),
        (1, "F", Colour::Orange, house),
        (7, "R", Colour::Violet, weather),
        (4, "", Colour::Violet, weather),
    ];
    let mut show = edit(Edit::Rename(words.show.to_owned()));
    for (which, key, colour, page) in buttons {
        let mut cue = make(&show, which);
        cue.colour = Some(colour);
        let index = usize::MAX;
        let page = page.to_owned();
        show = edit(Edit::AddButton {
            index,
            cue,
            page: String::new(),
        });
        let cue = show.panel.last().unwrap().cue.id;
        show = edit(Edit::UpdateButton {
            cue,
            key: key.to_owned(),
            again: Default::default(),
            page,
        });
    }

    let paths = Paths::under(&home);
    let doc = ShowDoc::new(show);
    let file = home.join(format!("{}.fauste-live", words.show));
    save_show(&file, &doc, 0).unwrap();
    let mut patch = Patch::default();
    for (output, channels) in [(main, vec![0, 1]), (effects, vec![0, 1])] {
        let device = DeviceRef {
            backend: "null".to_owned(),
            device: "null".to_owned(),
        };
        patch.set(output, Some(Route { device, channels }));
    }
    save_patch(&paths, &doc.id, &patch).unwrap();
    save_config(&paths.config_file(), &config).unwrap();
    let session = Session {
        show: Some(file),
        standby: Some(first),
        ..Session::default()
    };
    save_session(&paths, &session).unwrap();
}
