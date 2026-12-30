//! The window of the projection. Nobody uses it: it covers its screen, has no
//! pointer, and never asks for the keyboard (R123).

use std::io::{self, Write};
use std::sync::{Arc, Mutex, OnceLock, PoisonError};
use std::time::{Duration, Instant};

use crossbeam_channel::{Sender, unbounded};
use egui::{Event, Key};
use fl_link::{ProjectionStatus, frame};
use fl_model::{ControlAction, KeysConfig, Place, ScreenRef};
use fl_store::Paths;
use fl_video::Size;
use winit::dpi::{PhysicalPosition, PhysicalSize};
use winit::monitor::MonitorHandle;
use winit::window::Window;

use super::layers::Layers;
use super::{Order, ToProjector, Told};
use crate::logging;
use crate::ui::keys::Action;
use crate::ui::screen::Monitor;

/// How often it says that it is alive, and looks at its screen.
const LOOK: Duration = Duration::from_secs(1);
/// What was on the screen stays this long after the engine falls, until the
/// new projection covers it (R125).
const ALONE: Duration = Duration::from_secs(10);
/// How long the first picture is waited for before the window opens.
const FIRST: Duration = Duration::from_secs(4);
/// The window has this long to close by itself.
const CLOSE: Duration = Duration::from_millis(400);
/// The size of what is read for a window.
const REHEARSAL: Size = Size {
    width: 1280,
    height: 720,
};

/// What came from the engine.
#[derive(Default)]
struct Inbox {
    order: Option<Order>,
    close: bool,
    /// The engine is no longer there, since then.
    alone: Option<Instant>,
}

/// Reads its orders until the engine closes it, or for a while after it falls.
pub fn run(paths: &Paths) -> Result<(), String> {
    let _log = logging::start(&paths.logs, "projection");
    let mut input = io::stdin();
    let first = match frame::read::<ToProjector>(&mut input) {
        Ok(ToProjector::Order(order)) => *order,
        Ok(ToProjector::Close) => return Ok(()),
        Err(error) => return Err(format!("nobody says what to project: {error}")),
    };
    let place = first.place.clone();
    let inbox = Arc::new(Mutex::new(Inbox::default()));
    let waker = Arc::new(OnceLock::<egui::Context>::new());
    let (orders, wakes) = (inbox.clone(), waker.clone());
    std::thread::Builder::new()
        .name("fl-orders".to_owned())
        .spawn(move || listen(input, &orders, &wakes))
        .map_err(|error| error.to_string())?;
    let told = speak()?;
    // Another projection may still be there with the same picture: this one
    // only covers it once it has something to show.
    let mut layers = Layers::default();
    let keys = first.keys.clone();
    let start = Instant::now();
    let mut next = Some(Order {
        fade_ms: 0,
        ..first
    });
    while layers.is_opening() || next.is_some() {
        if let Some(order) = next.take() {
            layers.obey(
                order.clone(),
                size_of(&place, &order),
                Instant::now(),
                &|| {},
            );
        }
        if start.elapsed() > FIRST {
            break;
        }
        std::thread::sleep(Duration::from_millis(5));
        let mut inbox = inbox.lock().unwrap_or_else(PoisonError::into_inner);
        next = inbox.order.take();
    }
    let options = eframe::NativeOptions {
        viewport: viewport(&place),
        event_loop_builder: crate::ui::window::event_loop(),
        persist_window: false,
        ..Default::default()
    };
    let result = eframe::run_native(
        "fauste-live-projection",
        options,
        Box::new(move |cc| {
            // The letters of the application, for the texts.
            crate::ui::theme::apply(&cc.egui_ctx);
            let _ = waker.set(cc.egui_ctx.clone());
            Ok(Box::new(Projector {
                place,
                inbox,
                told,
                layers,
                keys,
                looked: None,
                status: ProjectionStatus::default(),
            }))
        }),
    );
    result.map_err(|error| format!("nothing is projected: {error}"))
}

fn viewport(place: &Place) -> egui::ViewportBuilder {
    let viewport = egui::ViewportBuilder::default()
        .with_app_id("com.sanchezfauste.FausteLive")
        .with_title("Fauste Live");
    match place {
        Place::Screen(screen) => {
            let viewport = viewport
                .with_decorations(false)
                .with_active(false)
                .with_always_on_top()
                .with_taskbar(false)
                .with_resizable(false)
                .with_clamp_size_to_monitor_size(false)
                .with_position([screen.x as f32, screen.y as f32])
                .with_inner_size([screen.width.max(1) as f32, screen.height.max(1) as f32]);
            // Without it, the window manager gives it the keyboard.
            if cfg!(target_os = "linux") {
                viewport.with_override_redirect(true)
            } else {
                viewport
            }
        }
        Place::Window | Place::None => viewport.with_inner_size([960.0, 540.0]),
    }
}

/// Answers from a thread of its own: an engine that does not read stops
/// nothing here.
fn speak() -> Result<Sender<Told>, String> {
    let (told, answers) = unbounded::<Told>();
    let speak = move || {
        let mut out = io::stdout();
        for told in answers {
            if frame::write(&mut out, &told)
                .and_then(|()| out.flush())
                .is_err()
            {
                return;
            }
        }
    };
    let thread = std::thread::Builder::new().name("fl-told".to_owned());
    thread.spawn(speak).map_err(|error| error.to_string())?;
    Ok(told)
}

fn listen(mut input: impl io::Read, inbox: &Mutex<Inbox>, ctx: &OnceLock<egui::Context>) {
    let wake = || {
        if let Some(ctx) = ctx.get() {
            ctx.request_repaint();
        }
    };
    let left = loop {
        let message = frame::read::<ToProjector>(&mut input);
        let mut inbox = inbox.lock().unwrap_or_else(PoisonError::into_inner);
        let over = match message {
            Ok(ToProjector::Order(order)) => {
                inbox.order = Some(*order);
                None
            }
            Ok(ToProjector::Close) => {
                inbox.close = true;
                Some(Duration::ZERO)
            }
            Err(error) => {
                tracing::warn!(%error, "the engine is no longer there");
                inbox.alone = Some(Instant::now());
                Some(ALONE)
            }
        };
        wake();
        if let Some(left) = over {
            break left;
        }
    };
    // Nothing of it is left behind, even if the window does not answer.
    std::thread::sleep(left);
    wake();
    std::thread::sleep(CLOSE);
    std::process::exit(0);
}

struct Projector {
    place: Place,
    inbox: Arc<Mutex<Inbox>>,
    told: Sender<Told>,
    layers: Layers,
    keys: KeysConfig,
    /// When it looked at its screen.
    looked: Option<Instant>,
    status: ProjectionStatus,
}

fn reference(monitor: &MonitorHandle) -> ScreenRef {
    let (at, size) = (monitor.position(), monitor.size());
    ScreenRef {
        name: monitor.name().unwrap_or_default(),
        x: at.x,
        y: at.y,
        width: size.width,
        height: size.height,
    }
}

/// The screens of the system, seen from the window of the show.
pub fn monitors(window: &Window) -> Vec<Monitor> {
    let own = window.current_monitor();
    let monitor = |monitor: MonitorHandle| Monitor {
        is_own: own.as_ref() == Some(&monitor),
        screen: reference(&monitor),
    };
    window.available_monitors().map(monitor).collect()
}

/// Which of them is the one that was chosen: by its name, and by its place
/// where two have the same. Its size and its place may have changed.
fn find(wanted: &ScreenRef, screens: &[ScreenRef]) -> Option<usize> {
    let named = |screen: &&ScreenRef| screen.name == wanted.name;
    let of_name = screens.iter().filter(named).count();
    let is_it = |screen: &ScreenRef| {
        let same_place = (screen.x, screen.y) == (wanted.x, wanted.y);
        screen.name == wanted.name && (of_name == 1 || same_place)
    };
    screens.iter().position(is_it)
}

impl Projector {
    /// Keeps the window on its screen, or hides it if it is not there (R124).
    fn look(&mut self, window: &Window) {
        let monitors: Vec<MonitorHandle> = window.available_monitors().collect();
        let screens: Vec<ScreenRef> = monitors.iter().map(reference).collect();
        let mut lost = false;
        match &self.place {
            Place::Screen(wanted) => match find(wanted, &screens) {
                Some(at) => {
                    if let Some(monitor) = monitors.get(at) {
                        put(window, monitor);
                    }
                    // The library shows it for the first time, when it has
                    // something to show.
                    if self.status.lost {
                        window.set_visible(true);
                    }
                }
                None => {
                    lost = true;
                    window.set_visible(false);
                }
            },
            Place::Window | Place::None => {}
        }
        if lost != self.status.lost {
            tracing::warn!(lost, ?screens, "the screen of the projection");
        }
        self.status = ProjectionStatus {
            on: true,
            lost,
            ..ProjectionStatus::default()
        };
        let _ = self.told.send(Told::Alive(self.status.clone()));
    }

    /// The keys of the show work here too (R123).
    fn keys(&self, ctx: &egui::Context) {
        let keys = &self.keys;
        let events = ctx.input(|i| i.events.clone());
        for event in events {
            let Event::Key {
                key,
                pressed: true,
                repeat: false,
                modifiers,
                ..
            } = event
            else {
                continue;
            };
            if modifiers.any() {
                continue;
            }
            let named = |action: &Action| Key::from_name(action.name(keys)) == Some(key);
            let action = match Action::ALL.into_iter().find(named) {
                Some(Action::Go) => ControlAction::Go,
                Some(Action::Stop) => ControlAction::FadeStopAll,
                Some(Action::Next) => ControlAction::Next,
                Some(Action::Previous) => ControlAction::Previous,
                // Here nobody knows whether something is paused, and to pause
                // is the safe one.
                Some(Action::Pause) => ControlAction::Pause,
                // The panel is not seen from here.
                Some(Action::PageNext | Action::PagePrevious) | None => continue,
            };
            let _ = self.told.send(Told::Key(action));
        }
    }

    fn close(&self) -> bool {
        let inbox = self.inbox.lock().unwrap_or_else(PoisonError::into_inner);
        inbox.close || inbox.alone.is_some_and(|since| since.elapsed() > ALONE)
    }
}

/// What the images are brought to.
fn size_of(place: &Place, order: &Order) -> Size {
    let size = match place {
        Place::Screen(screen) => Size {
            width: screen.width.clamp(16, 16_384),
            height: screen.height.clamp(16, 16_384),
        },
        Place::Window | Place::None => REHEARSAL,
    };
    size.within(order.max_height)
}

/// Covers a screen.
fn put(window: &Window, monitor: &MonitorHandle) {
    let (at, size) = (monitor.position(), monitor.size());
    let is_x11 = cfg!(target_os = "linux") && std::env::var_os("DISPLAY").is_some();
    if !is_x11 {
        let there =
            window.fullscreen().is_some() && window.current_monitor().as_ref() == Some(monitor);
        if !there {
            let whole = winit::window::Fullscreen::Borderless(Some(monitor.clone()));
            window.set_fullscreen(Some(whole));
        }
        return;
    }
    let is_there = window.outer_position().is_ok_and(|now| now == at);
    if !is_there {
        window.set_outer_position(PhysicalPosition::new(at.x, at.y));
    }
    if window.inner_size() != size {
        let _ = window.request_inner_size(PhysicalSize::new(size.width, size.height));
    }
}

impl eframe::App for Projector {
    /// It goes on while the window is hidden.
    fn logic(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        let now = Instant::now();
        if self.close() {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        }
        // The library shows the window by itself after its first image.
        let is_new = ctx.cumulative_pass_nr() < 5;
        let wait = if self.status.lost && is_new {
            Duration::ZERO
        } else {
            LOOK
        };
        if ctx.input(|i| i.viewport().close_requested()) {
            // On its own screen, a key of the system does not end it.
            if matches!(self.place, Place::Window) {
                let _ = self.told.send(Told::Closed);
            }
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
        }
        let due = |at: Instant| now.saturating_duration_since(at) >= wait;
        if self.looked.is_none_or(due) {
            self.looked = Some(now);
            if let Some(window) = frame.winit_window().cloned() {
                self.look(&window);
            }
        }
        let order = {
            let mut inbox = self.inbox.lock().unwrap_or_else(PoisonError::into_inner);
            inbox.order.take()
        };
        if let Some(order) = order {
            self.keys = order.keys.clone();
            let size = size_of(&self.place, &order);
            let waker = ctx.clone();
            let wake = move || waker.request_repaint();
            self.layers.obey(order, size, now, &wake);
        }
        let wait = self.layers.stays(now).unwrap_or(LOOK);
        ctx.request_repaint_after(if is_new { Duration::ZERO } else { wait });
    }

    fn ui(&mut self, ui: &mut egui::Ui, _: &mut eframe::Frame) {
        let now = Instant::now();
        let ctx = ui.ctx().clone();
        self.keys(&ctx);
        if matches!(self.place, Place::Screen(_)) {
            ctx.set_cursor_icon(egui::CursorIcon::None);
        }
        // The library shows the window after its first image, before it can be
        // hidden: on a screen that is not its own there is nothing in it (R124).
        if !self.status.lost {
            self.layers.draw(ui, now);
        }
        for (file, why) in self.layers.failed.drain(..) {
            let _ = self.told.send(Told::Failed { file, why });
        }
        // Something may have just begun to move.
        if let Some(wait) = self.layers.stays(now) {
            ctx.request_repaint_after(wait);
        }
    }

    fn clear_color(&self, _: &egui::Visuals) -> [f32; 4] {
        [0.0, 0.0, 0.0, 1.0]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn screen(name: &str, x: i32) -> ScreenRef {
        ScreenRef {
            name: name.into(),
            x,
            y: 0,
            width: 1920,
            height: 1080,
        }
    }

    #[test]
    fn r124_only_the_screen_that_was_chosen_will_do() {
        let two = [screen("A", 0), screen("B", 1920)];
        assert_eq!(find(&two[1], &two), Some(1));
        assert_eq!(find(&screen("B", 0), &two), Some(1), "it was moved");
        assert_eq!(find(&two[1], &two[..1]), None, "never another one");
        let twins = [screen("A", 0), screen("A", 1920)];
        assert_eq!(find(&twins[1], &twins), Some(1));
        assert_eq!(find(&screen("A", 7), &twins), None);
        assert_eq!(find(&twins[1], &[]), None);
    }
}
