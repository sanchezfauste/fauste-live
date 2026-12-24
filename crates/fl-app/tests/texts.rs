//! Every language has the same messages, and the screen uses them all.
#![allow(clippy::unwrap_used, clippy::panic)]

use std::collections::{BTreeMap, BTreeSet};

use fl_app::ui::i18n::{I18n, LOCALES, resolve};
use fluent_syntax::ast::Entry;

/// Each message, with the variables that it uses.
fn messages(source: &str) -> BTreeMap<String, BTreeSet<String>> {
    let parsed = fluent_syntax::parser::parse(source);
    let resource = parsed.unwrap_or_else(|(_, errors)| panic!("{errors:?}"));
    let mut found = BTreeMap::new();
    for entry in &resource.body {
        if let Entry::Message(message) = entry {
            let text = format!("{:?}", message.value);
            let variables = text.split("VariableReference { id: Identifier { name: \"");
            let names = variables.skip(1).filter_map(|rest| rest.split('"').next());
            let old = found.insert(
                message.id.name.to_owned(),
                names.map(str::to_owned).collect(),
            );
            assert!(old.is_none(), "{} is repeated", message.id.name);
        }
    }
    found
}

#[test]
fn every_language_has_the_same_messages() {
    let english = messages(LOCALES[0].source);
    assert_eq!(LOCALES[0].tag, "en-US");
    for locale in &LOCALES[1..] {
        assert_eq!(messages(locale.source), english, "{}", locale.tag);
    }
}

#[test]
fn the_screen_uses_every_message_and_no_other() {
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/ui");
    let mut source = String::new();
    for file in std::fs::read_dir(folder).unwrap() {
        source += &std::fs::read_to_string(file.unwrap().path()).unwrap();
    }
    // The report of the show is in the language of the screen too.
    source += include_str!("../src/report.rs");
    let english = messages(LOCALES[0].source);
    for key in english.keys() {
        assert!(source.contains(&format!("\"{key}\"")), "{key} is not used");
    }
    for call in [".t(\"", ".ta(\"", ".tn(\""] {
        for used in source.split(call).skip(1) {
            let key = used.split('"').next().unwrap();
            assert!(english.contains_key(key), "{key} is not in the texts");
        }
    }
}

#[test]
fn the_language_is_the_chosen_one_or_that_of_the_system() {
    let tag = |chosen, system| resolve(chosen, system).tag;
    assert_eq!(tag("es-ES", Some("en-US")), "es-ES");
    assert_eq!(tag("", Some("es_AR.UTF-8")), "es-ES");
    assert_eq!(tag("", Some("xx")), "en-US");
    assert_eq!(tag("nothing", None), "en-US");
}

#[test]
fn a_plural_and_an_argument() {
    let spanish = I18n::new("es-ES");
    assert_eq!(spanish.tn("scene-cues", 1), "1 cue");
    assert_eq!(spanish.tn("notices-more", 3), "3 avisos más");
    assert_eq!(
        spanish.ta("device-back", &[("device", "Mesa")]),
        "«Mesa» ha vuelto"
    );
}
