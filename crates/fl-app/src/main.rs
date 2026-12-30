// On Windows a window needs no terminal behind it.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::ffi::OsString;
use std::path::Path;
use std::process::ExitCode;

use fl_app::{console, host, projector, ui};
use fl_store::Paths;

const HELP: &str = "\
Fauste Live

  fauste-live           opens the window, and starts the engine if it does not run
  fauste-live <file>    the same, with that show
  fauste-live console   the same with a text interface
  fauste-live engine    the engine, which the application starts by itself
  fauste-live projection   the pictures and videos, which the engine starts
  fauste-live --version

An interface that falls is started again by the engine, with `--restarted`.

FAUSTE_LIVE_HOME      a folder for every file of the application
FAUSTE_LIVE_BACKEND   the only audio system to use; `null` makes no sound
";

fn main() -> ExitCode {
    let given: Vec<OsString> = std::env::args_os().skip(1).collect();
    let args: Vec<&str> = given.iter().map(|arg| arg.to_str().unwrap_or("")).collect();
    // The other process has another folder.
    let file = given.last().map(Path::new).filter(|file| file.is_file());
    let file = file.and_then(|file| std::path::absolute(file).ok());
    if args == ["--version"] {
        println!("Fauste Live {}", env!("CARGO_PKG_VERSION"));
        return ExitCode::SUCCESS;
    }
    let Some(paths) = Paths::system() else {
        eprintln!("this user has no folder for the files of the application");
        return ExitCode::FAILURE;
    };
    let result = match args.as_slice() {
        ["engine"] => host::run(&paths),
        ["projection"] => projector::window::run(&paths),
        [] => ui::window::run(&paths, false, None),
        ["--restarted"] => ui::window::run(&paths, true, None),
        ["console"] => console::run(&paths, false, None),
        ["console", "--restarted"] => console::run(&paths, true, None),
        [_] if file.is_some() => ui::window::run(&paths, false, file),
        ["console", _] if file.is_some() => console::run(&paths, false, file.as_deref()),
        _ => {
            println!("{HELP}");
            return ExitCode::SUCCESS;
        }
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            tracing::error!(error, "the process ends");
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}
