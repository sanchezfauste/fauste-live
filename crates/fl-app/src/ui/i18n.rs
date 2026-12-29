//! The texts, through Fluent. `en-US` is the source, and what another
//! language lacks is taken from it. A language is one file,
//! `locales/<tag>/main.ftl`, and one entry in [`LOCALES`].

use fluent_bundle::{FluentArgs, FluentBundle, FluentResource, FluentValue};
use unic_langid::LanguageIdentifier;

#[derive(Debug)]
pub struct Locale {
    /// The BCP-47 tag, and the folder under `locales/`.
    pub tag: &'static str,
    /// Its name in the language itself.
    pub name: &'static str,
    pub source: &'static str,
}

const ENGLISH: Locale = Locale {
    tag: "en-US",
    name: "English",
    source: include_str!("../../locales/en-US/main.ftl"),
};

pub const LOCALES: &[Locale] = &[
    ENGLISH,
    Locale {
        tag: "ca-ES",
        name: "Català",
        source: include_str!("../../locales/ca-ES/main.ftl"),
    },
    Locale {
        tag: "de-DE",
        name: "Deutsch",
        source: include_str!("../../locales/de-DE/main.ftl"),
    },
    Locale {
        tag: "es-ES",
        name: "Español",
        source: include_str!("../../locales/es-ES/main.ftl"),
    },
    Locale {
        tag: "eu-ES",
        name: "Euskara",
        source: include_str!("../../locales/eu-ES/main.ftl"),
    },
    Locale {
        tag: "fr-FR",
        name: "Français",
        source: include_str!("../../locales/fr-FR/main.ftl"),
    },
    Locale {
        tag: "gl-ES",
        name: "Galego",
        source: include_str!("../../locales/gl-ES/main.ftl"),
    },
    Locale {
        tag: "it-IT",
        name: "Italiano",
        source: include_str!("../../locales/it-IT/main.ftl"),
    },
    Locale {
        tag: "nl-NL",
        name: "Nederlands",
        source: include_str!("../../locales/nl-NL/main.ftl"),
    },
    Locale {
        tag: "pl-PL",
        name: "Polski",
        source: include_str!("../../locales/pl-PL/main.ftl"),
    },
    Locale {
        tag: "pt-PT",
        name: "Português",
        source: include_str!("../../locales/pt-PT/main.ftl"),
    },
];

type Bundle = FluentBundle<FluentResource>;

fn bundle(locale: &Locale) -> Option<Bundle> {
    let lang: LanguageIdentifier = locale.tag.parse().ok()?;
    // The tests keep the files clean. An error loses only its message.
    let resource =
        FluentResource::try_new(locale.source.to_owned()).unwrap_or_else(|(resource, _)| resource);
    let mut bundle = FluentBundle::new(vec![lang]);
    bundle.set_use_isolating(false);
    let _ = bundle.add_resource(resource);
    Some(bundle)
}

/// The one that was chosen, or that of the system, or English. The same tag
/// is better than the same language.
pub fn resolve(chosen: &str, system: Option<&str>) -> &'static Locale {
    let find = |wanted: &str| {
        let wanted = wanted.split(['.', '@']).next().unwrap_or_default();
        let wanted = wanted.replace('_', "-").to_ascii_lowercase();
        let language = |tag: &str| tag.split('-').next().unwrap_or_default().to_lowercase();
        let same = |l: &&Locale| l.tag.eq_ignore_ascii_case(&wanted);
        let near = |l: &&Locale| language(l.tag) == language(&wanted);
        LOCALES
            .iter()
            .find(same)
            .or_else(|| LOCALES.iter().find(near))
    };
    find(chosen)
        .or_else(|| system.and_then(find))
        .unwrap_or(&ENGLISH)
}

pub struct I18n {
    tag: &'static str,
    primary: Option<Bundle>,
    fallback: Option<Bundle>,
}

impl I18n {
    /// `chosen`: a tag, or empty for the language of the system.
    pub fn new(chosen: &str) -> Self {
        let system = sys_locale::get_locale();
        let locale = resolve(chosen, system.as_deref());
        Self {
            tag: locale.tag,
            primary: bundle(locale),
            fallback: bundle(&ENGLISH),
        }
    }

    /// The tag of the language of its texts.
    pub fn language(&self) -> &'static str {
        self.tag
    }

    pub fn t(&self, key: &str) -> String {
        self.ta(key, &[])
    }

    /// With arguments, which are already texts.
    pub fn ta(&self, key: &str, args: &[(&str, &str)]) -> String {
        let args = args
            .iter()
            .map(|(name, text)| (*name, FluentValue::from(*text)));
        self.format(key, &args.collect())
    }

    /// With `$n`, that chooses the plural.
    pub fn tn(&self, key: &str, n: usize) -> String {
        let n = FluentValue::from(n);
        self.format(key, &[("n", n)].into_iter().collect())
    }

    fn format(&self, key: &str, args: &FluentArgs<'_>) -> String {
        for bundle in [&self.primary, &self.fallback].into_iter().flatten() {
            if let Some(pattern) = bundle.get_message(key).and_then(|m| m.value()) {
                let mut errors = Vec::new();
                let text = bundle.format_pattern(pattern, Some(args), &mut errors);
                return text.into_owned();
            }
        }
        key.to_owned()
    }
}
