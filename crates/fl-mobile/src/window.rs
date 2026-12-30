//! The window, in the process of the activity. When the activity goes its
//! process ends, and the engine is in another one (N1).

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex, PoisonError};

use egui::{RawInput, Rect};
use fl_app::ui::media::audio_files;
use fl_app::ui::system::{System, Wanted};
use fl_app::ui::window;
use fl_store::{CopyError, Paths, adopt_show, keep_media};
use jni::errors::LogErrorAndDefault;
use jni::objects::{JObject, JObjectArray, JString, JValue};
use jni::signature::RuntimeMethodSignature;
use jni::strings::JNIString;
use jni::sys::jint;
use jni::{Env, EnvUnowned, JavaVM};
use winit::platform::android::activity::AndroidApp;
use winit::platform::android::activity::input::{TextInputState, TextSpan};

use crate::ime::ImeBridge;
use crate::insets::{Insets, safe_area};

/// What the activity said last, in physical pixels (`f32` bits): left, top,
/// right and bottom.
static INSETS: [AtomicU32; 4] = [const { AtomicU32::new(0) }; 4];
static BACK: AtomicBool = AtomicBool::new(false);
static KEEP_ON: AtomicBool = AtomicBool::new(false);
static CONTEXT: Mutex<Option<egui::Context>> = Mutex::new(None);

/// What the operator chose, or why it could not be brought.
type Answer = Result<Vec<String>, String>;
/// Who waits for it.
static ASKED: Mutex<Option<Sender<Answer>>> = Mutex::new(None);

/// What `MainActivity.pick` brings.
#[derive(Clone, Copy)]
enum Pick {
    OneAudio = 0,
    ManyAudio = 1,
    /// A folder with a show.
    Show = 2,
    /// The place for a folder of the application.
    Place = 3,
}

fn wake() {
    let context = CONTEXT.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(ctx) = context.as_ref() {
        ctx.request_repaint();
    }
}

struct Phone {
    app: AndroidApp,
    paths: Paths,
    /// Of the application, for what comes and goes.
    cache: PathBuf,
    ime: Mutex<ImeBridge>,
}

impl Phone {
    /// Calls a method of the activity that returns nothing.
    fn call(&self, name: &str, args: &[&str], number: Option<jint>) -> Result<(), String> {
        #[allow(unsafe_code)]
        // SAFETY: the pointer of the VM of this process, from the library of
        // the activity. It is good for as long as the process lives.
        let vm = unsafe { JavaVM::from_raw(self.app.vm_as_ptr().cast()) };
        // An exception of the activity comes back as an error, and does not
        // stay in the thread.
        let called = vm.attach_current_thread(|env| {
            #[allow(unsafe_code)]
            // SAFETY: a global reference that `self.app` keeps. `JObject` does
            // not release it.
            let activity = unsafe { JObject::from_raw(env, self.app.activity_as_ptr().cast()) };
            let texts: Vec<JString<'_>> = args
                .iter()
                .map(|text| env.new_string(text))
                .collect::<jni::errors::Result<_>>()?;
            let mut values: Vec<JValue<'_>> = number.into_iter().map(JValue::Int).collect();
            values.extend(texts.iter().map(|text| JValue::Object(text)));
            let number = if number.is_some() { "I" } else { "" };
            let texts = "Ljava/lang/String;".repeat(args.len());
            let signature = RuntimeMethodSignature::from_str(format!("({number}{texts})V"))?;
            let signature = signature.method_signature();
            env.call_method(&activity, JNIString::from(name), signature, &values)
                .map(drop)
        });
        called.map_err(|error: jni::errors::Error| error.to_string())
    }

    /// Asks the operator and waits for them.
    fn pick(&self, pick: Pick, folder: &Path) -> Answer {
        let (answer, wait): (Sender<Answer>, Receiver<Answer>) = channel();
        *ASKED.lock().unwrap_or_else(PoisonError::into_inner) = Some(answer);
        let folder = folder.to_string_lossy();
        self.call("pick", &[&folder], Some(pick as jint))?;
        wait.recv().unwrap_or(Ok(Vec::new()))
    }

    /// An empty folder for what comes and goes. It only has copies.
    fn fresh(&self, name: &str) -> Result<PathBuf, String> {
        let folder = self.cache.join(name);
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).map_err(|error| error.to_string())?;
        Ok(folder)
    }
}

impl System for Phone {
    fn choose(&self, wanted: &Wanted, _start: Option<PathBuf>) -> Result<Vec<PathBuf>, String> {
        let text = |error: std::io::Error| error.to_string();
        match wanted {
            Wanted::Audio { many, media } => {
                let pick = if *many {
                    Pick::ManyAudio
                } else {
                    Pick::OneAudio
                };
                let chosen = self.pick(pick, &self.fresh("in")?)?;
                if chosen.is_empty() {
                    return Ok(Vec::new());
                }
                let chosen: Vec<PathBuf> = chosen.into_iter().map(PathBuf::from).collect();
                let files = audio_files(&chosen);
                if files.is_empty() {
                    return Err("no audio file".to_owned());
                }
                let Some(media) = media else {
                    return Ok(files);
                };
                files
                    .iter()
                    .map(|file| keep_media(file, media).map_err(text))
                    .collect()
            }
            // It projects nothing, and does not ask for them.
            Wanted::Seen { .. } => Ok(Vec::new()),
            Wanted::Show => {
                let chosen = self.pick(Pick::Show, &self.fresh("in")?)?;
                let Some(folder) = chosen.first() else {
                    return Ok(Vec::new());
                };
                let show = adopt_show(Path::new(folder), &self.paths).map_err(text)?;
                Ok(vec![show])
            }
            // The application keeps the shows, so nobody asks for it.
            Wanted::ShowPlace(_) | Wanted::SheetPlace(..) => Ok(Vec::new()),
            // It is made here, and `deliver` asks where it goes.
            Wanted::Folder => Ok(vec![self.fresh("out")?]),
        }
    }

    fn open(&self, path: &Path) -> std::io::Result<()> {
        self.call("open", &[&path.to_string_lossy()], None)
            .map_err(std::io::Error::other)
    }

    fn deliver(&self, folder: &Path) -> Result<PathBuf, CopyError> {
        let answer = self.pick(Pick::Place, folder);
        let _ = std::fs::remove_dir_all(folder);
        match answer {
            Ok(place) => match place.first() {
                Some(place) => Ok(place.into()),
                None => Err(CopyError::Stopped),
            },
            Err(why) => Err(CopyError::Io(why)),
        }
    }

    fn is_touched(&self) -> bool {
        true
    }

    fn goes_back(&self) -> bool {
        BACK.swap(false, Ordering::AcqRel)
    }

    fn hide(&self) {
        if let Err(error) = self.call("hide", &[], None) {
            tracing::warn!(error, "the window stays");
        }
    }

    /// The loop of the window does not end by itself here.
    fn leave(&self) {
        if let Err(error) = self.call("leave", &[], None) {
            tracing::warn!(error, "the window does not go");
        }
    }

    fn keep_on(&self, on: bool) {
        KEEP_ON.store(on, Ordering::Release);
    }

    fn input(&self, ctx: &egui::Context, raw: &mut RawInput) {
        let mut context = CONTEXT.lock().unwrap_or_else(PoisonError::into_inner);
        context.get_or_insert_with(|| ctx.clone());
        drop(context);
        let mut ime = self.ime.lock().unwrap_or_else(PoisonError::into_inner);
        let focused = ctx.memory(|m| m.focused());
        if ime.restart_for(focused, &raw.events) {
            // What the keyboard held is of another field, or of another
            // place of this one.
            self.app.set_text_input_state(TextInputState {
                text: String::new(),
                selection: TextSpan { start: 0, end: 0 },
                compose_region: None,
            });
            return;
        }
        let text = self.app.text_input_state().text;
        raw.events.extend(ime.update(&text));
    }

    fn room(&self, screen: Rect, pixels_per_point: f32) -> Rect {
        let [left, top, right, bottom] = INSETS
            .each_ref()
            .map(|side| f32::from_bits(side.load(Ordering::Relaxed)));
        let insets = Insets {
            left,
            top,
            right,
            bottom,
        };
        safe_area(screen, insets, pixels_per_point)
    }
}

#[allow(unsafe_code)]
// SAFETY: the library of the activity looks this function up by its name, and
// no other one in the process has it.
#[unsafe(no_mangle)]
fn android_main(app: AndroidApp) {
    let Some(home) = app.internal_data_path() else {
        return;
    };
    let paths = Paths::under(&home).with_shelf();
    let cache = home.with_file_name("cache");
    let phone = Arc::new(Phone {
        app: app.clone(),
        paths: paths.clone(),
        cache,
        ime: Mutex::new(ImeBridge::new()),
    });
    // The activity copies them there. A test package has none.
    let notices = home.join("licenses/THIRD-PARTY.html");
    let notices = Some(notices).filter(|file| file.is_file());
    let options = eframe::NativeOptions {
        android_app: Some(app),
        ..Default::default()
    };
    if let Err(error) = window::run_on(&paths, phone.clone(), options, notices, false, None) {
        tracing::error!(error, "the window ends");
    }
    phone.leave();
}

#[allow(unsafe_code)]
// SAFETY: a JNI entry point found by its name; the signature is that of
// `external fun setInsets(left: Int, top: Int, right: Int, bottom: Int)`.
#[unsafe(no_mangle)]
pub extern "system" fn Java_com_sanchezfauste_faustelive_Native_setInsets(
    _env: EnvUnowned<'_>,
    _this: JObject<'_>,
    left: jint,
    top: jint,
    right: jint,
    bottom: jint,
) {
    for (side, value) in INSETS.iter().zip([left, top, right, bottom]) {
        side.store((value.max(0) as f32).to_bits(), Ordering::Relaxed);
    }
    wake();
}

#[allow(unsafe_code)]
// SAFETY: as above; `external fun back()`.
#[unsafe(no_mangle)]
pub extern "system" fn Java_com_sanchezfauste_faustelive_Native_back(
    _env: EnvUnowned<'_>,
    _this: JObject<'_>,
) {
    BACK.store(true, Ordering::Release);
    wake();
}

#[allow(unsafe_code)]
// SAFETY: as above; `external fun keepOn(): Boolean`.
#[unsafe(no_mangle)]
pub extern "system" fn Java_com_sanchezfauste_faustelive_Native_keepOn(
    _env: EnvUnowned<'_>,
    _this: JObject<'_>,
) -> jni::sys::jboolean {
    KEEP_ON.load(Ordering::Acquire)
}

#[allow(unsafe_code)]
// SAFETY: as above; `external fun picked(paths: Array<String>, error: String)`.
#[unsafe(no_mangle)]
pub extern "system" fn Java_com_sanchezfauste_faustelive_Native_picked(
    mut env: EnvUnowned<'_>,
    _this: JObject<'_>,
    paths: JObjectArray<'_, JString<'_>>,
    error: JString<'_>,
) {
    let read = |env: &mut Env<'_>| -> jni::errors::Result<Answer> {
        let error = error.try_to_string(env)?;
        if !error.is_empty() {
            return Ok(Err(error));
        }
        let mut all = Vec::new();
        for index in 0..paths.len(env)? {
            let path = paths.get_element(env, index)?;
            all.push(path.try_to_string(env)?);
            env.delete_local_ref(path);
        }
        Ok(Ok(all))
    };
    // The window waits for an answer, whatever happens here.
    let answer = env.with_env(|env| -> jni::errors::Result<Option<Answer>> {
        Ok(Some(read(env).unwrap_or_else(|error| {
            env.exception_clear();
            Err(error.to_string())
        })))
    });
    let answer = answer
        .resolve::<LogErrorAndDefault>()
        .unwrap_or_else(|| Err("the answer could not be read".to_owned()));
    let asked = ASKED.lock().unwrap_or_else(PoisonError::into_inner).take();
    if let Some(asked) = asked {
        let _ = asked.send(answer);
    }
}
