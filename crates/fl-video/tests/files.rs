//! With real files. Those with videos need `ffmpeg`, and do nothing without
//! it unless `FAUSTE_LIVE_NEEDS_FFMPEG` is there, as in CI on Linux.
#![allow(clippy::unwrap_used, clippy::indexing_slicing, clippy::panic)]

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

use fl_video::{About, Frame, Frames, Size, find, probe, still};

const SIZE: Size = Size {
    width: 64,
    height: 48,
};

fn has_ffmpeg() -> bool {
    let there = find().is_some();
    assert!(there || std::env::var_os("FAUSTE_LIVE_NEEDS_FFMPEG").is_none());
    there
}

/// Runs `ffmpeg` to make a file.
fn make(folder: &Path, name: &str, args: &str) -> PathBuf {
    let file = folder.join(name);
    let made = Command::new(find().unwrap().ffmpeg)
        .args(["-v", "error", "-y"])
        .args(args.split_whitespace())
        .arg(&file)
        .status();
    assert!(made.unwrap().success());
    file
}

/// Its first second is red and the second one is blue.
const TWO: &str = "-f lavfi -i color=red:s=64x48:r=25:d=1 -f lavfi -i color=blue:s=64x48:r=25:d=1 \
     -filter_complex [0][1]concat=n=2 -c:v mpeg4 -q:v 2";

fn wait(frames: &mut Frames) -> Option<Frame> {
    let until = Instant::now() + Duration::from_secs(20);
    loop {
        if let Some(frame) = frames.take() {
            return Some(frame);
        }
        if frames.is_ended() {
            return None;
        }
        assert!(Instant::now() < until, "nothing comes");
        std::thread::sleep(Duration::from_millis(1));
    }
}

fn all(mut frames: Frames) -> Vec<(f64, Frame)> {
    let mut found = Vec::new();
    while let Some(frame) = wait(&mut frames) {
        found.push((frames.time_of(frame.place), frame));
    }
    found
}

fn is(pixel: &[u8], colour: [u8; 3]) -> bool {
    pixel.iter().zip(colour).all(|(a, b)| a.abs_diff(b) < 40)
}

fn middle(pixels: &[u8]) -> &[u8] {
    let at = SIZE.bytes() / 2 + SIZE.width as usize * 2;
    &pixels[at..at + 3]
}

const RED: [u8; 3] = [255, 0, 0];
const BLUE: [u8; 3] = [0, 0, 255];

#[test]
fn each_image_comes_with_its_time() {
    if !has_ffmpeg() {
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    let file = make(dir.path(), "a.mp4", TWO);
    let about = probe(&file).unwrap();
    assert!((about.secs.unwrap() - 2.0).abs() < 0.05, "{about:?}");
    assert_eq!((about.rate, about.has_sound), (25.0, false));
    let found = all(Frames::open(&file, &about, 0.0, SIZE, false).unwrap());
    assert!((49..=51).contains(&found.len()), "{}", found.len());
    for (at, frame) in &found {
        assert_eq!(frame.pixels.len(), SIZE.bytes());
        let colour = if *at < 0.99 { RED } else { BLUE };
        assert!(is(middle(&frame.pixels), colour), "at {at}");
    }
    let found = all(Frames::open(&file, &about, 1.5, SIZE, false).unwrap());
    assert!((12..=14).contains(&found.len()), "{}", found.len());
    assert!(
        found
            .iter()
            .all(|(at, f)| *at >= 1.5 && is(middle(&f.pixels), BLUE))
    );
}

#[test]
fn it_is_seen_whole_or_covers_the_screen() {
    if !has_ffmpeg() {
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    let wide = "-f lavfi -i color=red:s=128x48:r=25:d=0.2 -c:v mpeg4 -q:v 2";
    let file = make(dir.path(), "a b, 'c' [d]:e.mp4", wide);
    let about = probe(&file).unwrap();
    let first = |fill| {
        let mut frames = Frames::open(&file, &about, 0.0, SIZE, fill).unwrap();
        wait(&mut frames).unwrap().pixels
    };
    let (whole, fill) = (first(false), first(true));
    assert!(is(&whole[..3], [0; 3]) && is(middle(&whole), RED));
    assert!(is(&fill[..3], RED) && is(middle(&fill), RED));
}

#[test]
fn one_with_sound_says_so_and_a_damaged_one_is_an_error() {
    if !has_ffmpeg() {
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    let args = "-f lavfi -i color=red:s=64x48:r=30:d=1 -f lavfi -i sine=d=1 -c:v mpeg4";
    let file = make(dir.path(), "a.mkv", args);
    assert!(probe(&file).unwrap().has_sound);
    let song = make(dir.path(), "a.wav", "-f lavfi -i sine=d=1");
    assert!(probe(&song).is_err(), "there is nothing to see");
    let bytes = std::fs::read(&file).unwrap();
    let cut = dir.path().join("cut.mkv");
    std::fs::write(&cut, &bytes[..200]).unwrap();
    assert!(probe(&cut).is_err());
    assert!(probe(&dir.path().join("none.mp4")).is_err());
    let about = About {
        secs: None,
        rate: 25.0,
        has_sound: false,
    };
    let mut frames = Frames::open(&cut, &about, 0.0, SIZE, false).unwrap();
    assert_eq!(wait(&mut frames), None);
    assert!(!frames.why().is_empty());
}

#[test]
fn a_list_of_parts_does_not_open_the_network() {
    if !has_ffmpeg() {
        return;
    }
    let nobody = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    nobody.set_nonblocking(true).unwrap();
    let port = nobody.local_addr().unwrap().port();
    let dir = tempfile::tempdir().unwrap();
    let list = dir.path().join("a.ts");
    let text = format!("#EXTM3U\n#EXTINF:1,\nhttp://127.0.0.1:{port}/a.ts\n#EXT-X-ENDLIST\n");
    std::fs::write(&list, text).unwrap();
    assert!(probe(&list).is_err());
    assert!(nobody.accept().is_err(), "nobody called");
}

#[test]
fn one_that_is_left_ends_its_program_at_once() {
    if !has_ffmpeg() {
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    let args = "-f lavfi -i testsrc=s=64x48:r=25:d=60 -c:v mpeg4";
    let file = make(dir.path(), "a.mp4", args);
    let about = probe(&file).unwrap();
    let mut frames = Frames::open(&file, &about, 0.0, SIZE, false).unwrap();
    wait(&mut frames).unwrap();
    let start = Instant::now();
    drop(frames);
    assert!(start.elapsed() < Duration::from_secs(2));
}

#[test]
fn a_picture_is_on_black_at_the_size_of_the_screen() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("a.png");
    let mut picture = image::RgbaImage::from_pixel(100, 20, image::Rgba([255, 0, 0, 255]));
    picture.put_pixel(50, 10, image::Rgba([0; 4]));
    picture.save(&file).unwrap();
    let whole = still(&file, SIZE, false).unwrap();
    assert_eq!(whole.len(), SIZE.bytes());
    assert!(is(&whole[..3], [0; 3]));
    let fill = still(&file, SIZE, true).unwrap();
    assert!(is(&fill[..3], RED));
    for pixels in [whole, fill] {
        assert!(
            pixels.chunks(4).all(|pixel| pixel[3] == 255),
            "nothing is seen through"
        );
    }
    let bad = dir.path().join("b.png");
    std::fs::write(&bad, b"no picture").unwrap();
    assert!(still(&bad, SIZE, false).is_err());
    assert!(still(&dir.path().join("none.png"), SIZE, false).is_err());
}

#[test]
fn the_size_keeps_its_shape() {
    let screen = Size {
        width: 3840,
        height: 2160,
    };
    let less = Size {
        width: 1920,
        height: 1080,
    };
    assert_eq!(screen.within(1080), less);
    assert_eq!(less.within(2160), less);
}
