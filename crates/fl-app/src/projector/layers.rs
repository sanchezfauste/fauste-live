//! What is on the screen, and what enters over it.

use std::time::{Duration, Instant};

use egui::text::LayoutJob;
use egui::{Align, Color32, ColorImage, Context, Rect, TextureHandle, TextureOptions, Ui, Vec2};
use fl_model::{ScreenText, TextPlace};
use fl_video::Size;

use super::follow::Follow;
use super::load::{Images, Loaded, Loading};
use super::{Order, Thing, What};
use crate::ui::theme;

/// How often it draws while something moves. The screen makes it wait more.
const DRAW: Duration = Duration::from_millis(4);
/// Files that are open before their moment.
const READY: usize = 3;

struct Layer {
    /// What it is. `None`: black.
    thing: Option<Thing>,
    images: Option<Images>,
    follow: Option<Follow>,
    texture: Option<TextureHandle>,
    since: Instant,
    fade: Duration,
}

impl Layer {
    /// How much of it is seen.
    fn part(&self, now: Instant) -> f32 {
        if self.fade.is_zero() {
            return 1.0;
        }
        let gone = now.saturating_duration_since(self.since);
        (gone.as_secs_f32() / self.fade.as_secs_f32()).min(1.0)
    }
}

/// The last one is over all the others.
#[derive(Default)]
pub struct Layers {
    layers: Vec<Layer>,
    order: Option<Order>,
    coming: Option<Loading>,
    ready: Vec<Loading>,
    /// Those that could not be seen, and why.
    pub failed: Vec<(std::path::PathBuf, String)>,
    /// To tell the textures apart.
    count: u64,
    /// When the last order came.
    told: Option<Instant>,
}

fn image(size: Size, pixels: &[u8]) -> ColorImage {
    let size = [size.width as usize, size.height as usize];
    ColorImage::from_rgba_premultiplied(size, pixels)
}

impl Layers {
    /// Takes what the engine says.
    pub fn obey(
        &mut self,
        order: Order,
        size: Size,
        now: Instant,
        wake: &(impl Fn() + Clone + Send + 'static),
    ) {
        self.told = Some(now);
        let last = self.order.as_ref();
        let is_other = match (last.map(|last| (last.serial, &last.shown)), &order.shown) {
            (None, None) => false,
            (None, Some(_)) => true,
            (Some((serial, old)), new) => {
                let same = match (old, new) {
                    (None, None) => true,
                    (Some(old), Some(new)) => old.is_same(new),
                    _ => false,
                };
                serial != order.serial || !same
            }
        };
        if is_other {
            self.coming = None;
            match &order.shown {
                None => self.enter(None, None, order.fade_ms, now),
                Some(thing) => {
                    let near = |loading: &mut Loading| serves(&loading.thing, thing);
                    let ready = self.ready.extract_if(.., near).next();
                    let loading =
                        ready.unwrap_or_else(|| Loading::start(thing.clone(), size, wake.clone()));
                    self.coming = Some(loading);
                }
            }
        }
        if let Some(Thing {
            what: What::Video(playing),
            ..
        }) = order.shown
            && self.coming.is_none()
            && let Some(follow) = self
                .layers
                .last_mut()
                .and_then(|layer| layer.follow.as_mut())
        {
            follow.tell(playing, now);
        }
        // The sound of a video ended, and its last image stays (R117).
        if let Some(thing) = order
            .shown
            .as_ref()
            .filter(|thing| thing.what == What::Last)
            && self.coming.is_none()
            && let Some(layer) = self.layers.last_mut()
        {
            layer.follow = None;
            layer.thing = Some(thing.clone());
        }
        let wanted = |loading: &mut Loading| {
            let mut next = order.next.iter();
            next.any(|thing| serves(&loading.thing, thing) && thing.stamp == loading.thing.stamp)
        };
        self.ready.retain_mut(wanted);
        for thing in &order.next {
            let is_there = self
                .ready
                .iter()
                .any(|loading| serves(&loading.thing, thing));
            if !is_there && self.ready.len() < READY {
                let loading = Loading::start(thing.clone(), size, wake.clone());
                self.ready.push(loading);
            }
        }
        self.order = Some(order);
    }

    fn enter(&mut self, thing: Option<Thing>, images: Option<Images>, fade_ms: u32, now: Instant) {
        let follow = match thing.as_ref().map(|thing| thing.what) {
            // It has gone on while its file was opened.
            Some(What::Video(playing)) => Some(Follow::new(playing, self.told.unwrap_or(now))),
            _ => None,
        };
        // Black over black is nothing.
        if thing.is_none() && self.layers.last().is_none_or(|last| last.thing.is_none()) {
            return;
        }
        self.layers.push(Layer {
            thing,
            images,
            follow,
            texture: None,
            since: now,
            fade: Duration::from_millis(fade_ms.into()),
        });
    }

    /// Brings in what was being opened, once it can be seen (R120).
    fn attend(&mut self, ctx: &Context, now: Instant) {
        let Some(coming) = &mut self.coming else {
            return;
        };
        let seen = coming.look();
        let file = coming.thing.file.clone();
        match seen {
            Ok(false) => {}
            Err(why) => {
                tracing::warn!(file = %file.display(), why, "it is not seen");
                self.coming = None;
                self.failed.push((file, why));
            }
            Ok(true) => {
                let loaded = self.coming.take().and_then(Loading::take);
                let Some(Loaded { size, images }) = loaded else {
                    return;
                };
                let (shown, fade_ms) = match &self.order {
                    Some(order) => (order.shown.clone(), order.fade_ms),
                    None => return,
                };
                if matches!(images, Images::Text) {
                    self.enter(shown, Some(images), fade_ms, now);
                    return;
                }
                self.count += 1;
                let name = format!("layer {}", self.count);
                let first = match &images {
                    Images::Picture(pixels) => image(size, pixels),
                    Images::Video(_) | Images::Text => {
                        let whole = [size.width as usize, size.height as usize];
                        ColorImage::filled(whole, Color32::BLACK)
                    }
                };
                let texture = ctx.load_texture(name, first, TextureOptions::LINEAR);
                self.enter(shown, Some(images), fade_ms, now);
                if let Some(layer) = self.layers.last_mut() {
                    layer.texture = Some(texture);
                }
            }
        }
    }

    /// Whether what must be seen is not ready. One that fails never will.
    pub fn is_opening(&mut self) -> bool {
        let coming = self.coming.as_mut();
        coming.is_some_and(|coming| matches!(coming.look(), Ok(false)))
    }

    /// How long the screen stays as it is. `None`: until something is asked.
    pub fn stays(&self, now: Instant) -> Option<Duration> {
        let of_layer = |layer: &Layer| {
            if layer.part(now) < 1.0 {
                return Some(DRAW);
            }
            match (&layer.images, &layer.follow) {
                (Some(Images::Video(video)), Some(follow)) if follow.is_paused() => {
                    video.is_late().then_some(DRAW)
                }
                (Some(Images::Video(video)), Some(follow)) => Some(video.stays(follow.at(now))),
                (Some(Images::Video(video)), None) => (!video.is_over()).then_some(DRAW),
                _ => None,
            }
        };
        let coming = self.coming.as_ref().map(|_| DRAW);
        coming
            .into_iter()
            .chain(self.layers.iter().filter_map(of_layer))
            .min()
    }

    pub fn draw(&mut self, ui: &mut Ui, now: Instant) {
        self.attend(ui.ctx(), now);
        // What is covered is over.
        if let Some(top) = self.layers.iter().rposition(|layer| layer.part(now) >= 1.0) {
            self.layers.drain(..top);
        }
        let area = ui.max_rect();
        ui.painter().rect_filled(area, 0.0, Color32::BLACK);
        for layer in &mut self.layers {
            let part = (layer.part(now) * 255.0).round() as u8;
            let Some(texture) = &mut layer.texture else {
                ui.painter()
                    .rect_filled(area, 0.0, Color32::from_black_alpha(part));
                let text = layer.thing.as_ref().and_then(|thing| thing.text.as_ref());
                if let Some(text) = text {
                    words(ui, area, text, Color32::from_white_alpha(part));
                }
                continue;
            };
            let [width, height] = texture.resolution();
            if let Some(Images::Video(video)) = &mut layer.images {
                let new = match &layer.follow {
                    Some(follow) => video.at(follow.at(now), follow.looped(), now),
                    None => video.last(),
                };
                if let Some(pixels) = new {
                    let size = Size {
                        width: width as u32,
                        height: height as u32,
                    };
                    texture.set(image(size, &pixels), TextureOptions::LINEAR);
                }
            }
            let own = Vec2::new(width as f32, height as f32);
            let scale = (area.width() / own.x).min(area.height() / own.y);
            let place = Rect::from_center_size(area.center(), own * scale);
            let whole = Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
            // What is around a picture of another shape is black too.
            if place != area {
                ui.painter()
                    .rect_filled(area, 0.0, Color32::from_black_alpha(part));
            }
            ui.painter()
                .image(texture.id(), place, whole, Color32::from_white_alpha(part));
        }
    }
}

/// Letters are measured at this size and drawn at their own, so that looking
/// for the one that fits does not fill the memory of the letters.
const MEASURE: f32 = 32.0;
/// What stays free at each side, as a part of the screen.
const MARGIN: f32 = 0.05;

/// Draws a text in its place, smaller if it does not fit (R146).
fn words(ui: &Ui, area: Rect, text: &ScreenText, colour: Color32) {
    let room = area.shrink2(area.size() * MARGIN);
    if text.text.trim().is_empty() || !room.is_positive() {
        return;
    }
    let lay = |size: f32, wide: f32| {
        let mut job = LayoutJob::simple(text.text.clone(), theme::medium(size), colour, wide);
        job.halign = Align::Center;
        ui.painter().layout_job(job)
    };
    let fits = |size: f32| {
        let small = lay(MEASURE, room.width() * MEASURE / size).size() * size / MEASURE;
        small.x <= room.width() && small.y <= room.height()
    };
    let mut size = area.height() * text.part();
    while size > 4.0 && !fits(size) {
        size *= 0.93;
    }
    let galley = lay(size, room.width());
    let y = match text.place {
        TextPlace::Top => room.top(),
        TextPlace::Middle => room.center().y - galley.size().y / 2.0,
        TextPlace::Bottom => room.bottom() - galley.size().y,
    };
    let at = egui::pos2(room.center().x, y);
    ui.painter().galley(at, galley, colour);
}

/// Whether one that was opened is at the right place for the other.
fn serves(loaded: &Thing, thing: &Thing) -> bool {
    let near = match (loaded.what, thing.what) {
        (What::Video(own), What::Video(wanted)) => (wanted.secs - own.secs).abs() < 0.5,
        (own, wanted) => own == wanted,
    };
    near && loaded.is_same(thing)
}
