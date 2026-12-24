use std::process::ExitCode;

use fl_app::{console, host};
use fl_store::Paths;

const HELP: &str = "\
Fauste Live

  fauste-live [console]    opens the show, and starts the engine if it does not run
  fauste-live console --restarted    the same without orders: the engine starts it again so
  fauste-live engine       the engine, which the application starts by itself

FAUSTE_LIVE_HOME      a folder for every file of the application
FAUSTE_LIVE_BACKEND   the only audio system to use; `null` makes no sound
";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let Some(paths) = Paths::system() else {
        eprintln!("this user has no folder for the files of the application");
        return ExitCode::FAILURE;
    };
    let result = match args.as_slice() {
        ["engine"] => host::run(&paths),
        [] | ["console"] => console::run(&paths, false),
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
