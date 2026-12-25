//! The calls of the Kotlin class `Engine`, in the process of the service
//! (N1 to N4). None of them waits, except `start`, which only starts a
//! thread, and `close`.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, LazyLock};
use std::time::{Duration, Instant};

use fl_app::outside::Outside;
use fl_app::{audio, host};
use fl_link::{Client, Kind, ToEngine};
use fl_store::Paths;
use jni::EnvUnowned;
use jni::errors::LogErrorAndDefault;
use jni::objects::{JObject, JString};
use jni::sys::jint;

/// The engine runs, or is about to.
const RUNS: jint = 1;
/// The service must stay, and the device awake.
const ACTIVE: jint = 2;

static OUTSIDE: LazyLock<Arc<Outside>> = LazyLock::new(Arc::default);
static RUNNING: AtomicBool = AtomicBool::new(false);

/// One that falls so many times, one after another, is not started again.
const FALLS: u32 = 3;
const CALM: Duration = Duration::from_secs(60);
const CLOSE: Duration = Duration::from_secs(4);

fn paths(home: &Path) -> Paths {
    Paths::under(home).with_shelf()
}

/// Null when the system has no memory for it.
fn text<'a>(env: &mut EnvUnowned<'a>, text: &str) -> JString<'a> {
    env.with_env(|env| env.new_string(text))
        .resolve::<LogErrorAndDefault>()
}

/// Nothing when it cannot be read.
fn read(env: &mut EnvUnowned<'_>, text: &JString<'_>) -> Option<String> {
    env.with_env(|env| text.try_to_string(env).map(Some))
        .resolve::<LogErrorAndDefault>()
}

/// Until it is closed. One that falls is started again, with the show as it
/// was and nothing playing (P6).
fn run(home: &Path) {
    let paths = paths(home);
    let _log = fl_app::logging::start(&paths.logs, "engine");
    let mut falls = 0;
    loop {
        let start = Instant::now();
        let outside = Some(OUTSIDE.clone());
        let run = || host::run_with(&paths, audio::backends(), outside);
        match catch_unwind(AssertUnwindSafe(run)) {
            Ok(Ok(())) => return,
            Ok(Err(error)) => tracing::error!(error, "the engine ended"),
            Err(_) => tracing::error!("the engine fell"),
        }
        falls = if start.elapsed() > CALM { 1 } else { falls + 1 };
        if falls > FALLS {
            return;
        }
    }
}

/// `context`: that of the application, which the sound needs.
#[allow(unsafe_code)]
// SAFETY: a JNI entry point found by its name; the signature is that of
// `external fun start(context: Context, home: String)`.
#[unsafe(no_mangle)]
pub extern "system" fn Java_com_sanchezfauste_faustelive_Engine_start(
    mut env: EnvUnowned<'_>,
    _this: JObject<'_>,
    context: JObject<'_>,
    home: JString<'_>,
) {
    static CONTEXT: std::sync::Once = std::sync::Once::new();
    CONTEXT.call_once(|| {
        let ready = env.with_env(|env| -> jni::errors::Result<()> {
            let vm = env.get_java_vm()?;
            // Never released: it is of use for as long as the process lives.
            let context = env.new_global_ref(&context)?.into_raw();
            #[allow(unsafe_code)]
            // SAFETY: the VM is that of the process, the reference is global and
            // is never released, and this is done once. The library of the
            // activity, which also does it, is never started in this process.
            unsafe {
                ndk_context::initialize_android_context(vm.get_raw().cast(), context.cast());
            }
            Ok(())
        });
        ready.resolve::<LogErrorAndDefault>();
    });
    let Some(home) = read(&mut env, &home) else {
        return;
    };
    if RUNNING.swap(true, Ordering::AcqRel) {
        return;
    }
    let work = move || {
        run(&PathBuf::from(home));
        RUNNING.store(false, Ordering::Release);
    };
    let thread = std::thread::Builder::new().name("fl-host".to_owned());
    if thread.spawn(work).is_err() {
        RUNNING.store(false, Ordering::Release);
    }
}

#[allow(unsafe_code)]
// SAFETY: as above; `external fun state(): Int`.
#[unsafe(no_mangle)]
pub extern "system" fn Java_com_sanchezfauste_faustelive_Engine_state(
    _env: EnvUnowned<'_>,
    _this: JObject<'_>,
) -> jint {
    let mut state = 0;
    if RUNNING.load(Ordering::Acquire) {
        state |= RUNS;
    }
    if OUTSIDE.seen().active {
        state |= ACTIVE;
    }
    state
}

#[allow(unsafe_code)]
// SAFETY: as above; `external fun show(): String`.
#[unsafe(no_mangle)]
pub extern "system" fn Java_com_sanchezfauste_faustelive_Engine_show<'a>(
    mut env: EnvUnowned<'a>,
    _this: JObject<'a>,
) -> JString<'a> {
    text(&mut env, &OUTSIDE.seen().show)
}

#[allow(unsafe_code)]
// SAFETY: as above; `external fun sounding(): String`.
#[unsafe(no_mangle)]
pub extern "system" fn Java_com_sanchezfauste_faustelive_Engine_sounding<'a>(
    mut env: EnvUnowned<'a>,
    _this: JObject<'a>,
) -> JString<'a> {
    text(&mut env, &OUTSIDE.seen().sounding)
}

#[allow(unsafe_code)]
// SAFETY: as above; `external fun soundTaken()`.
#[unsafe(no_mangle)]
pub extern "system" fn Java_com_sanchezfauste_faustelive_Engine_soundTaken(
    _env: EnvUnowned<'_>,
    _this: JObject<'_>,
) {
    OUTSIDE.sound_taken();
}

#[allow(unsafe_code)]
// SAFETY: as above; `external fun setGone(gone: Boolean)`.
#[unsafe(no_mangle)]
pub extern "system" fn Java_com_sanchezfauste_faustelive_Engine_setGone(
    _env: EnvUnowned<'_>,
    _this: JObject<'_>,
    gone: jni::sys::jboolean,
) {
    OUTSIDE.set_gone(gone);
}

/// Ends in order, with everything saved. It waits for a moment.
#[allow(unsafe_code)]
// SAFETY: as above; `external fun close(home: String)`.
#[unsafe(no_mangle)]
pub extern "system" fn Java_com_sanchezfauste_faustelive_Engine_close(
    mut env: EnvUnowned<'_>,
    _this: JObject<'_>,
    home: JString<'_>,
) {
    let Some(home) = read(&mut env, &home) else {
        return;
    };
    let until = Instant::now() + CLOSE;
    let folder = paths(Path::new(&home)).data;
    if !RUNNING.load(Ordering::Acquire) {
        return;
    }
    let Ok(client) = Client::connect(&folder, CLOSE, Kind::Window, || {}) else {
        return;
    };
    client.send(ToEngine::Close { stop: true });
    while RUNNING.load(Ordering::Acquire) && Instant::now() < until {
        std::thread::sleep(Duration::from_millis(20));
    }
}
