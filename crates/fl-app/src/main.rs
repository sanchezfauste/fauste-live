// On Windows a window needs no terminal behind it.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::process::ExitCode;

use fl_app::{console, host, projector, ui};
use fl_store::Paths;

const HELP: &str = "\
Fauste Live

  fauste-live           opens the window, and starts the engine if it does not run
  fauste-live console   the same with a text interface
  fauste-live engine    the engine, which the application starts by itself
  fauste-live projection   the pictures and videos, which the engine starts
  fauste-live --version

An interface that falls is started again by the engine, with `--restarted`.

FAUSTE_LIVE_HOME      a folder for every file of the application
FAUSTE_LIVE_BACKEND   the only audio system to use; `null` makes no sound
";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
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
        [] => ui::window::run(&paths, false),
        ["--restarted"] => ui::window::run(&paths, true),
        ["console"] => console::run(&paths, false),
        ["console", "--restarted"] => console::run(&paths, true),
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
