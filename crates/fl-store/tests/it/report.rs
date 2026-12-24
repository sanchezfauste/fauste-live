use std::fs;
use std::path::Path;

use fl_store::Reporter;

fn row(fields: &[&str]) -> Vec<String> {
    fields.iter().map(|field| (*field).to_owned()).collect()
}

fn names(folder: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(folder)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    names
}

#[test]
fn i1_each_show_has_its_table() {
    let dir = tempfile::tempdir().unwrap();
    let folder = dir.path().join("reports");
    let reporter = Reporter::spawn(folder.clone()).unwrap();
    reporter.row(row(&["before", "any report"]));
    reporter.start("2026-12-24 20-30-00", "Winter: 1", 9, row(&["Time", "Cue"]));
    reporter.row(row(&["20:30:01", "He said \"no\", twice"]));
    reporter.row(row(&["20:30:02", "=1+1"]));
    reporter.end();
    reporter.row(row(&["after", "it"]));
    drop(reporter);
    assert_eq!(names(&folder), ["2026-12-24 20-30-00 Winter- 1.csv"]);
    let text = fs::read_to_string(folder.join("2026-12-24 20-30-00 Winter- 1.csv")).unwrap();
    assert_eq!(
        text,
        "\u{feff}Time,Cue\r\n20:30:01,\"He said \"\"no\"\", twice\"\r\n20:30:02,'=1+1\r\n"
    );
}

#[test]
fn i2_only_the_last_reports_stay_and_other_files_are_not_touched() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("0 my notes.csv"), "mine").unwrap();
    let reporter = Reporter::spawn(dir.path().to_path_buf()).unwrap();
    for day in 1..=4 {
        let stamp = format!("2026-12-0{day} 20-00-00");
        reporter.start(&stamp, "Winter", 2, row(&["x"]));
    }
    // Two in the same second.
    reporter.start("2026-12-04 20-00-00", "Winter", 2, row(&["y"]));
    drop(reporter);
    assert_eq!(
        names(dir.path()),
        [
            "0 my notes.csv",
            "2026-12-04 20-00-00 Winter (2).csv",
            "2026-12-04 20-00-00 Winter.csv",
        ]
    );
}
