//! The UI's strings, through Fluent (Project Fluent's `fluent-bundle`): every string the app shows comes from
//! `locales/<language>/florastack.ftl`, compiled in ([`LANGUAGES`]). [`tr`] looks a
//! message up by its key, [`tr_args`] with arguments, in the language chosen ([`choose`], which takes effect at once:
//! the user's choice, or the system's language when the app has it, [`follow_system`]) and else in English, so that a
//! translation missing a message shows the English one; a key no file has shows as itself, so a missing string is
//! visible rather than blank. Tests check that the code uses no key the English file lacks, that the file holds no
//! message the code doesn't use, and that every translation parses, has the English messages (or says in a comment
//! which it lacks) and no others, fills in the same arguments and has only characters that the app can draw.
//! `book/src/dev/translating.md` says how to add a language.
//!
//! What the engine says comes from it in English, for every client alike, and a translation overrides it here:
//!
//! - Commands' titles, summaries and help texts, with the messages `command-<name>-title`, `command-<name>-summary` and
//!   `command-<name>-help` ([`command_title`], [`command_summary`], [`command_help`]), the name's dot written as a
//!   hyphen (`command-align-run-title`). The undo steps have the titles of the commands that made them.
//! - The stages of jobs, with `stage-<title>`, the title's words joined by hyphens ([`stage`]).
//! - The built-in presets, with `built-in-<id>-name` and `built-in-<id>-description` ([`preset_text`]).
//! - Errors, whose messages stay in English, with a sentence before them that says in the user's language what went
//!   wrong, by the error's code: `error-<code>` ([`error_text`]).
//!
//! `locales/en-US/engine.ftl` lists all of these in English for translators. The app doesn't read it: a test writes it
//! from the engine, and fails when it is out of date.

use std::sync::{Arc, OnceLock, PoisonError, RwLock};

use fluent_bundle::concurrent::FluentBundle;
use fluent_bundle::{FluentArgs, FluentResource, FluentValue};
use unic_langid::LanguageIdentifier;

/// The English strings, compiled in.
pub(crate) const EN_US: &str = include_str!("../locales/en-US/florastack.ftl");

/// A language the app has strings for.
#[derive(Clone, Copy, Debug)]
pub struct Language {
    /// Its BCP 47 tag: the language alone (`es`) when one translation serves every region, with the region (`pt-BR`)
    /// when it doesn't.
    pub tag: &'static str,
    /// Its name in itself, as the menu and the Preferences dialog list it.
    pub name: &'static str,
    /// Whether no one who speaks it has reviewed the translation yet, which the lists say.
    pub beta: bool,
    /// Its strings, compiled in.
    strings: &'static str,
}

/// The languages the app has strings for. English comes first: it is the default, and what the others fall back on.
pub const LANGUAGES: [Language; 6] = [
    Language { tag: "en-US", name: "English", beta: false, strings: EN_US },
    Language { tag: "es", name: "Español", beta: true, strings: include_str!("../locales/es/florastack.ftl") },
    Language { tag: "pt-BR", name: "Português (Brasil)", beta: true, strings: include_str!("../locales/pt-BR/florastack.ftl") },
    Language { tag: "fr", name: "Français", beta: true, strings: include_str!("../locales/fr/florastack.ftl") },
    Language { tag: "de", name: "Deutsch", beta: true, strings: include_str!("../locales/de/florastack.ftl") },
    Language { tag: "ja", name: "日本語", beta: true, strings: include_str!("../locales/ja/florastack.ftl") },
];

type Bundle = FluentBundle<FluentResource>;
/// A language other than English, by its tag, and its strings.
type Chosen = Option<(String, Arc<Bundle>)>;

/// A bundle of the strings `text` for language `tag`; a syntax error or a duplicate leaves out what it spoils, with a
/// warning.
fn bundle_of(tag: &str, text: &str) -> Bundle {
    let id: LanguageIdentifier = tag.parse().unwrap_or_default();
    let mut bundle = FluentBundle::new_concurrent(vec![id]);
    // Isolation marks around arguments help right-to-left scripts, and show as boxes in some fonts: languages
    // written left to right have no need of them.
    bundle.set_use_isolating(is_right_to_left(tag));
    let resource = FluentResource::try_new(text.to_owned()).unwrap_or_else(|(resource, errors)| {
        tracing::warn!("the {tag} strings have {} syntax errors", errors.len());
        resource
    });
    if let Err(errors) = bundle.add_resource(resource) {
        tracing::warn!("the {tag} strings have {} duplicate messages", errors.len());
    }
    bundle
}

/// Whether language `tag` is written right to left.
fn is_right_to_left(tag: &str) -> bool {
    let language = tag.split(['-', '_']).next().unwrap_or_default();
    ["ar", "fa", "he", "ur", "ps", "yi", "dv", "ckb", "sd", "ug"].contains(&language)
}

/// The English bundle, which every other falls back on.
fn english() -> &'static Bundle {
    static ENGLISH: OnceLock<Bundle> = OnceLock::new();
    ENGLISH.get_or_init(|| bundle_of("en-US", EN_US))
}

/// The language chosen, when it isn't English: its tag and its bundle.
fn chosen() -> &'static RwLock<Chosen> {
    static CHOSEN: OnceLock<RwLock<Chosen>> = OnceLock::new();
    CHOSEN.get_or_init(|| RwLock::new(None))
}

/// The first of the languages `preferred` (BCP 47 tags, or POSIX locales' `es_MX`) that `available` has: the same tag,
/// or else the same language for another region (`es` for `es-MX`, `pt-BR` for `pt-PT`). What isn't a language tag,
/// such as the `C` locale, is passed over.
fn best<'a>(preferred: impl IntoIterator<Item = String>, available: &[&'a str]) -> Option<&'a str> {
    let parsed: Vec<(LanguageIdentifier, &'a str)> = available.iter().filter_map(|tag| Some((tag.parse().ok()?, *tag))).collect();
    preferred.into_iter().filter_map(|tag| tag.parse::<LanguageIdentifier>().ok()).find_map(|wanted| {
        let same = parsed.iter().find(|(id, _)| *id == wanted);
        same.or_else(|| parsed.iter().find(|(id, _)| id.language == wanted.language)).map(|(_, tag)| *tag)
    })
}

/// The languages the user prefers in the system, the first one first, once [`follow_system`] read them.
static PREFERRED: OnceLock<Vec<String>> = OnceLock::new();

/// Reads the languages the user prefers from the system (in a browser, from the browser), for [`choose`] to follow. The
/// app calls it when it starts in a window; tests and the offscreen app don't, and are in English on every machine.
pub fn follow_system() {
    PREFERRED.get_or_init(|| sys_locale::get_locales().collect());
}

/// What [`follow_system`] read: nothing until then.
fn preferred() -> &'static [String] {
    PREFERRED.get().map(Vec::as_slice).unwrap_or_default()
}

/// The language the app takes when the user chose none: the system's, or English when the app doesn't have it or
/// doesn't follow the system.
pub fn system_language() -> &'static Language {
    let tag = best(preferred().iter().cloned(), &LANGUAGES.map(|l| l.tag));
    LANGUAGES.iter().find(|l| Some(l.tag) == tag).unwrap_or(&LANGUAGES[0])
}

/// The language whose forms Han characters take, which Chinese, Japanese and Korean draw differently: the UI's when it
/// is written with them, or else the first such language the user prefers in the system, for the file names in it.
/// `None` when there is neither.
pub fn han_language() -> Option<String> {
    han_among(std::iter::once(language()).chain(preferred().iter().cloned()))
}

/// The first of `tags` that is a language written with Han characters.
fn han_among(tags: impl IntoIterator<Item = String>) -> Option<String> {
    tags.into_iter().find(|tag| tag.parse::<LanguageIdentifier>().is_ok_and(|id| ["ja", "ko", "zh"].contains(&id.language.as_str())))
}

/// Shows the UI in the language `chosen`, the tag of one of [`LANGUAGES`], from the next frame on; in the system's
/// ([`system_language`]) for `None`, or for a language that this version of the app doesn't have.
pub fn choose(chosen: Option<&str>) {
    let language = chosen.and_then(|tag| {
        let found = LANGUAGES.iter().find(|l| l.tag == tag);
        if found.is_none() {
            tracing::warn!("the language {tag} isn't one the app has: following the system's");
        }
        found
    });
    let language = language.unwrap_or_else(system_language);
    use_strings(language.tag, language.strings);
}

/// A name, such as a setting's, inside a sentence: lower-cased, but in a language that writes its nouns with a capital
/// (German).
pub fn in_sentence(name: &str) -> String {
    let capitalized = language().parse::<LanguageIdentifier>().is_ok_and(|id| id.language.as_str() == "de");
    if capitalized { name.to_owned() } else { name.to_lowercase() }
}

/// The language the UI is shown in.
pub fn language() -> String {
    chosen().read().unwrap_or_else(PoisonError::into_inner).as_ref().map_or_else(|| LANGUAGES[0].tag.to_owned(), |(tag, _)| tag.clone())
}

/// Shows the UI in `tag` with the strings `text`, falling back on English; English alone for `en-US`. The app's own
/// languages come through [`choose`]: this takes any, for tests.
pub fn use_strings(tag: &str, text: &str) {
    let bundle = (tag != LANGUAGES[0].tag).then(|| (tag.to_owned(), Arc::new(bundle_of(tag, text))));
    *chosen().write().unwrap_or_else(PoisonError::into_inner) = bundle;
}

/// The message `key` with `args`: the chosen language's, or English, or the key itself when neither has it.
fn format(key: &str, args: Option<&FluentArgs<'_>>) -> String {
    translated(key, args).or_else(|| format_in(english(), key, args)).unwrap_or_else(|| key.to_owned())
}

/// The message `key` with `args` in the chosen language; `None` in English, and when the translation lacks it.
fn translated(key: &str, args: Option<&FluentArgs<'_>>) -> Option<String> {
    let bundle = chosen().read().unwrap_or_else(PoisonError::into_inner).as_ref().map(|(_, b)| Arc::clone(b))?;
    format_in(&bundle, key, args)
}

/// The message `key` with `args` in `bundle`, if it has one.
fn format_in(bundle: &Bundle, key: &str, args: Option<&FluentArgs<'_>>) -> Option<String> {
    let pattern = bundle.get_message(key)?.value()?;
    let mut errors = Vec::new();
    let text = bundle.format_pattern(pattern, args, &mut errors);
    if !errors.is_empty() {
        tracing::debug!("the string {key} has {} formatting errors", errors.len());
    }
    Some(text.into_owned())
}

/// The message `key`. See the module documentation.
pub fn tr(key: &str) -> String {
    format(key, None)
}

/// The message `key` with named arguments.
pub fn tr_args(key: &str, args: &[(&str, FluentValue<'_>)]) -> String {
    let mut fluent = FluentArgs::new();
    for (name, value) in args {
        fluent.set(*name, value.clone());
    }
    format(key, Some(&fluent))
}

/// The key of a command's message `kind` (`title`, `summary` or `help`).
fn command_key(name: &str, kind: &str) -> String {
    format!("command-{}-{kind}", name.replace('.', "-"))
}

/// A command's message `kind`, if the translation has one.
fn command_text(name: &str, kind: &str) -> Option<String> {
    translated(&command_key(name, kind), None)
}

/// A command's title: the translation's, or the registry's English.
pub fn command_title(name: &str, registry: &str) -> String {
    command_text(name, "title").unwrap_or_else(|| registry.to_owned())
}

/// A command's summary: the translation's, or the registry's English.
pub fn command_summary(name: &str, registry: &str) -> String {
    command_text(name, "summary").unwrap_or_else(|| registry.to_owned())
}

/// A command's help text, which the command palette shows: the translation's, or the registry's English.
pub fn command_help(name: &str, registry: &str) -> String {
    command_text(name, "help").unwrap_or_else(|| registry.to_owned())
}

/// The key of a job's stage, by its English title.
fn stage_key(title: &str) -> String {
    format!("stage-{}", title.to_lowercase().replace(' ', "-"))
}

/// A job's stage: the translation's, or the engine's English `title`.
pub fn stage(title: &str) -> String {
    translated(&stage_key(title), None).unwrap_or_else(|| title.to_owned())
}

/// The key of the message `kind` (`name` or `description`) of the built-in preset `id`.
fn preset_key(id: &str, kind: &str) -> String {
    format!("built-in-{id}-{kind}")
}

/// The `kind` (`name` or `description`) of the built-in preset `id`: the translation's, or the engine's `english`.
pub fn preset_text(id: &str, kind: &str, english: &str) -> String {
    translated(&preset_key(id, kind), None).unwrap_or_else(|| english.to_owned())
}

/// The code of an image that can't be read for display, which isn't the engine's: no command reads it.
pub const VIEW_ERROR: &str = "view";

/// The key of the sentence that introduces an error, by its code (`notFound`: `error-not-found`).
fn error_key(code: &str) -> String {
    code.chars().fold("error-".to_owned(), |mut key, c| {
        if c.is_ascii_uppercase() {
            key.push('-');
        }
        key.push(c.to_ascii_lowercase());
        key
    })
}

/// An error's `message`, after a sentence in the user's language that says what kind of error it is and which command,
/// titled `command`, it stopped. In English, the message alone, which says as much itself.
pub fn error_text(code: &str, command: &str, message: &str) -> String {
    let mut args = FluentArgs::new();
    args.set("command", command.to_owned());
    match translated(&error_key(code), Some(&args)) {
        Some(sentence) => format!("{sentence} {message}"),
        None => message.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use std::collections::{BTreeMap, BTreeSet};
    use std::fmt::Write as _;
    use std::path::Path;

    use florastack_engine::{CommandError, Registry, Stage, model::Preset};

    use super::*;

    /// The sentences that introduce errors, by their codes. They are shown in other languages only.
    const ERRORS: [(&str, &str); 17] = [
        ("unknownCommand", "{ $command } isn't a command."),
        ("params", "{ $command } can't work with these settings."),
        ("unavailable", "{ $command } can't run now."),
        ("conflict", "{ $command } has to wait for a job that is running."),
        ("notFound", "{ $command } needs something that isn't there."),
        ("forbidden", "{ $command } isn't allowed on this connection."),
        ("cancelled", "{ $command } was cancelled."),
        ("project", "The project couldn't be read, changed or saved."),
        ("frame", "A frame can't be used."),
        ("codec", "An image file couldn't be read or written."),
        ("raw", "A RAW file couldn't be read."),
        ("align", "The frames couldn't be aligned."),
        ("stack", "The frames couldn't be stacked."),
        ("retouch", "The strokes couldn't be painted."),
        ("adjust", "The adjustments couldn't be applied."),
        ("internal", "{ $command } failed because of a mistake in the program."),
        (VIEW_ERROR, "The image can't be shown."),
    ];

    /// Every text of the engine's that a translation can override, with its key and its English as Fluent writes it,
    /// in groups with a heading each. (Commands' help texts can be too; the plan leaves them in English.)
    fn engine_texts() -> Vec<(&'static str, Vec<(String, String)>)> {
        // On one line, with the braces that Fluent would read as a placeholder quoted.
        let literal = |text: &str| {
            text.split_whitespace().collect::<Vec<_>>().join(" ").chars().fold(String::new(), |mut line, c| {
                if matches!(c, '{' | '}') {
                    line.extend(["{\"", c.to_string().as_str(), "\"}"]);
                } else {
                    line.push(c);
                }
                line
            })
        };
        let registry = Registry::standard();
        let commands = registry.list();
        let presets = florastack_engine::commands::preset::BUILT_IN;
        vec![
            (
                "Commands: the titles the menus' undo, the jobs and the command palette show, and the palette's summaries",
                commands
                    .iter()
                    .flat_map(|c| [(command_key(c.name, "title"), literal(c.title)), (command_key(c.name, "summary"), literal(c.summary))])
                    .collect(),
            ),
            ("The stages of jobs, beside their progress", Stage::ALL.iter().map(|s| (stage_key(s.title()), literal(s.title()))).collect()),
            (
                "The built-in presets",
                presets
                    .iter()
                    .flat_map(|(id, text)| {
                        let preset = Preset::parse(text).unwrap();
                        [("name", preset.name), ("description", preset.description)]
                            .map(|(kind, english)| (preset_key(id, kind), literal(&english.unwrap())))
                    })
                    .collect(),
            ),
            (
                "What introduces an error, before its details in English; $command is the title of the command it stopped",
                ERRORS.iter().map(|(code, english)| (error_key(code), (*english).to_owned())).collect(),
            ),
        ]
    }

    /// The source files' text, but this one's (whose tests name keys that don't exist).
    fn sources() -> Vec<String> {
        let mut texts = Vec::new();
        let mut dirs = vec![Path::new(env!("CARGO_MANIFEST_DIR")).join("src")];
        while let Some(dir) = dirs.pop() {
            for entry in std::fs::read_dir(&dir).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    dirs.push(path);
                } else if path.extension().is_some_and(|e| e == "rs") && !path.ends_with("i18n.rs") {
                    texts.push(std::fs::read_to_string(&path).unwrap());
                }
            }
        }
        texts
    }

    /// The keys the sources pass to `tr` and `tr_args` as string literals.
    fn called_keys(sources: &[String]) -> BTreeSet<String> {
        let mut keys = BTreeSet::new();
        for text in sources {
            for call in ["tr(\"", "tr_args(\""] {
                for piece in text.split(call).skip(1) {
                    if let Some(end) = piece.find('"') {
                        keys.insert(piece[..end].to_owned());
                    }
                }
            }
        }
        keys
    }

    /// The string literals that name a key by its prefix: the settings' labels and tooltips, which pass through helpers
    /// on their way to `tr`.
    fn prefixed(sources: &[String]) -> BTreeSet<String> {
        const PREFIXES: [&str; 15] = [
            "adjust-",
            "capture-",
            "tip-",
            "setting-",
            "align-",
            "framing-",
            "tone-",
            "decisions-",
            "brush-",
            "export-",
            "prefs-",
            "preset-",
            "compression-",
            "subsampling-",
            "dng-look-",
        ];
        let key = |text: &str| !text.is_empty() && text.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
        sources
            .iter()
            .flat_map(|text| text.split('"').skip(1).step_by(2))
            .filter(|text| key(text) && PREFIXES.iter().any(|p| text.starts_with(p)))
            .map(str::to_owned)
            .collect()
    }

    /// The messages of a Fluent file, with their values as it writes them.
    fn messages(text: &str) -> BTreeMap<String, String> {
        let mut messages: Vec<(String, String)> = Vec::new();
        for line in text.lines().filter(|l| !l.starts_with('#')) {
            match line.split_once('=') {
                Some((id, value)) if line.starts_with(|c: char| c.is_ascii_alphabetic()) => messages.push((id.trim().to_owned(), value.to_owned())),
                _ => {
                    if let Some((_, value)) = messages.last_mut() {
                        value.extend(["\n", line]);
                    }
                }
            }
        }
        let count = messages.len();
        let messages: BTreeMap<String, String> = messages.into_iter().collect();
        assert_eq!(messages.len(), count, "a message is there twice");
        messages
    }

    /// The message ids the English file defines.
    fn defined_keys() -> BTreeSet<String> {
        messages(EN_US).into_keys().collect()
    }

    /// The arguments a message's value names.
    fn arguments(value: &str) -> BTreeSet<String> {
        let name = |rest: &str| rest.chars().take_while(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_')).collect::<String>();
        value.split('$').skip(1).map(name).collect()
    }

    /// What a translation translates: the English file's messages and the engine's texts.
    fn english_messages() -> BTreeMap<String, String> {
        let engine = engine_texts().into_iter().flat_map(|(_, texts)| texts);
        messages(EN_US).into_iter().chain(engine).collect()
    }

    #[test]
    fn the_english_strings_parse() {
        assert!(FluentResource::try_new(EN_US.to_owned()).is_ok(), "florastack.ftl has syntax errors");
    }

    #[test]
    fn every_key_the_code_uses_has_a_string_and_every_string_is_used() {
        let sources = sources();
        let defined = defined_keys();
        let mut used = called_keys(&sources);
        used.extend(crate::actions::Action::ALL.iter().map(|a| a.label_key().to_owned()));
        used.extend(crate::prefs::Tab::ALL.iter().map(|t| t.label_key().to_owned()));
        used.extend(crate::prefs::Method::ALL.iter().map(|m| m.label_key().to_owned()));
        used.extend(prefixed(&sources));
        let missing: Vec<&String> = used.difference(&defined).collect();
        assert!(missing.is_empty(), "keys without a string in florastack.ftl: {missing:?}");
        // A key can also be named where it is chosen (a label's, a setting's) and passed to `tr` later.
        let unused: Vec<&String> = defined.iter().filter(|key| !sources.iter().any(|t| t.contains(&format!("\"{key}\"")))).collect();
        assert!(unused.is_empty(), "strings in florastack.ftl that the code never names: {unused:?}");
    }

    #[test]
    fn every_translation_parses_and_has_only_the_english_messages() {
        let english = defined_keys();
        let engine: BTreeSet<String> = engine_texts()
            .into_iter()
            .flat_map(|(_, texts)| texts)
            .map(|(key, _)| key)
            .chain(Registry::standard().list().iter().map(|c| command_key(c.name, "help")))
            .collect();
        assert!(!LANGUAGES[0].beta, "English is what the others are checked against");
        for Language { tag, name, strings: text, .. } in LANGUAGES {
            assert!(tag.parse::<LanguageIdentifier>().is_ok(), "{tag} isn't a language tag");
            assert!(!name.is_empty(), "{tag} has no name");
            assert!(FluentResource::try_new(text.to_owned()).is_ok(), "the {tag} strings have syntax errors");
            let keys = messages(text);
            let extra: Vec<&String> = keys.keys().filter(|k| !english.contains(*k) && !engine.contains(*k)).collect();
            assert!(extra.is_empty(), "{tag} has messages English doesn't: {extra:?}");
        }
    }

    /// A translation has a message for every English one, or says that it hasn't, so that whoever adds an English
    /// string finds which translations lack it, and so do the translators.
    #[test]
    fn every_translation_says_which_messages_it_lacks() {
        let english = english_messages();
        for Language { tag, strings: text, .. } in &LANGUAGES[1..] {
            let has = messages(text);
            let said: BTreeSet<&str> = text.lines().filter_map(|l| l.strip_prefix("# Untranslated: ")).map(str::trim).collect();
            let lacks: BTreeSet<&str> = english.keys().filter(|key| !has.contains_key(*key)).map(String::as_str).collect();
            let unsaid = lacks.difference(&said).fold(String::new(), |lines, key| lines + "# Untranslated: " + key + "\n");
            assert!(unsaid.is_empty(), "translate these in locales/{tag}/florastack.ftl, or add these lines at its end:\n{unsaid}");
            let stale: Vec<&&str> = said.difference(&lacks).collect();
            assert!(stale.is_empty(), "locales/{tag}/florastack.ftl says it lacks messages that it has, or that no longer exist: {stale:?}");
        }
    }

    /// A translation's message names the arguments that the English one does, reads without errors whatever the counts,
    /// and starts and ends as the English one does where that matters: the space before a unit and the ellipsis of what
    /// opens a dialog.
    #[test]
    fn every_translation_fills_in_the_same_arguments() {
        let english = english_messages();
        for Language { tag, strings: text, .. } in &LANGUAGES[1..] {
            let bundle = bundle_of(tag, text);
            for (key, value) in messages(text) {
                let Some(original) = english.get(&key) else { continue };
                let names = arguments(original);
                assert_eq!(arguments(&value), names, "the arguments of {key} in {tag}");
                for count in [0, 1, 2, 5, 21, 1_000_000] {
                    let mut args = FluentArgs::new();
                    for name in &names {
                        args.set(name.clone(), count);
                    }
                    let mut errors = Vec::new();
                    let shown = bundle.format_pattern(bundle.get_message(&key).unwrap().value().unwrap(), Some(&args), &mut errors);
                    assert!(errors.is_empty(), "{key} in {tag}: {errors:?}");
                    assert!(!shown.trim().is_empty(), "{key} is blank in {tag}");
                    assert_eq!(shown.starts_with(' '), original.trim_start().starts_with("{\" \"}"), "the space before {key} in {tag}");
                }
                assert_eq!(value.trim_end().ends_with('…'), original.trim_end().ends_with('…'), "the ellipsis of {key} in {tag}");
            }
        }
    }

    /// egui's bundled fonts have every character of every language's strings, in both families, but those of languages
    /// written with Han characters, which the system's fonts draw (`fonts.rs`).
    #[test]
    fn the_fonts_have_every_character_of_every_translation() {
        let ctx = egui::Context::default();
        for Language { tag, name, strings: text, .. } in LANGUAGES {
            if han_among([tag.to_owned()]).is_some() {
                continue;
            }
            let characters: BTreeSet<char> =
                messages(text).values().flat_map(|v| v.chars()).chain(name.chars()).filter(|c| !c.is_control()).collect();
            let mut lacking: BTreeSet<char> = BTreeSet::new();
            let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
                for font in [egui::FontId::proportional(14.0), egui::FontId::monospace(14.0)] {
                    ui.fonts_mut(|fonts| lacking.extend(characters.iter().filter(|c| !fonts.has_glyph(&font, **c))));
                }
            });
            output.textures_delta.clear();
            assert!(lacking.is_empty(), "no font has these characters of the {tag} strings: {lacking:?}");
        }
    }

    #[test]
    fn every_error_code_has_a_sentence() {
        let codes: BTreeSet<&str> = ERRORS.iter().map(|(code, _)| *code).collect();
        assert_eq!(codes, CommandError::CODES.into_iter().chain([VIEW_ERROR]).collect());
    }

    /// `locales/en-US/engine.ftl`, which `cargo xtask book --update-reference` writes by running this test with
    /// `FLORASTACK_UPDATE_REFERENCE` set.
    #[test]
    fn the_engine_s_texts_are_listed_for_translators() {
        let mut text = "# What the engine says, in English: the messages a translation adds to its florastack.ftl to say it in its language.\n\
             # The app doesn't read this file. Generated from the engine by a test of apps/florastack/src/i18n.rs: don't edit it,\n\
             # run `cargo xtask book --update-reference`.\n"
            .to_owned();
        for (heading, texts) in engine_texts() {
            write!(text, "\n## {heading}\n\n").unwrap();
            for (key, english) in texts {
                writeln!(text, "{key} = {english}").unwrap();
            }
        }
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("locales/en-US/engine.ftl");
        if std::env::var_os("FLORASTACK_UPDATE_REFERENCE").is_some() {
            std::fs::write(&path, &text).unwrap();
        }
        let committed = std::fs::read_to_string(&path).unwrap_or_default().replace("\r\n", "\n");
        assert!(committed == text, "{} is out of date: run `cargo xtask book --update-reference` and commit it", path.display());

        // What a translator starts from gives the engine's own words back.
        let bundle = bundle_of("en-GB", &text);
        let shown = |key: &str| format_in(&bundle, key, None).unwrap_or_else(|| panic!("{key} is missing"));
        for command in Registry::standard().list() {
            assert_eq!(shown(&command_key(command.name, "title")), command.title);
            assert_eq!(shown(&command_key(command.name, "summary")), command.summary.split_whitespace().collect::<Vec<_>>().join(" "));
        }
        for stage in Stage::ALL {
            assert_eq!(shown(&stage_key(stage.title())), stage.title());
        }
    }

    #[test]
    fn a_language_takes_effect_at_once_and_falls_back_on_english() {
        // A translation of one message and one command's title, which no other test reads: tests run side by side. Under
        // a tag whose language doesn't capitalize nouns, which another test's output description would show.
        use_strings(
            "nl-NL",
            "test-only-greeting = Hallo { $name }\ncommand-test-only-title = Nur ein Test\nstage-only-testing = Nur Test\n\
             built-in-test-only-name = Prüfung\nerror-test-only = „{ $command }“ geht nicht.\n",
        );
        assert_eq!(language(), "nl-NL");
        assert_eq!(tr_args("test-only-greeting", &[("name", FluentValue::from("Welt"))]), "Hallo Welt");
        assert_eq!(command_title("test.only", "Only a test"), "Nur ein Test");
        assert_eq!(command_summary("test.only", "Tests."), "Tests.", "English where it has none");
        assert_eq!(stage("Only testing"), "Nur Test");
        assert_eq!(stage("Aligning frames"), "Aligning frames");
        assert_eq!(preset_text("test-only", "name", "Test"), "Prüfung");
        assert_eq!(preset_text("test-only", "description", "Tests."), "Tests.");
        assert_eq!(
            error_text("testOnly", "Nur ein Test", "`test.only` can't run now: no"),
            "„Nur ein Test“ geht nicht. `test.only` can't run now: no"
        );
        assert_eq!(error_text("stack", "Stack", "no frames"), "no frames", "the message alone without a sentence for its code");
        assert_eq!(tr("action-undo"), english_of("action-undo"), "English for a message it lacks");
        choose(Some("xx-XX"));
        assert_eq!(language(), "en-US", "a language the app doesn't have leaves the system's, which tests don't read");
        assert_eq!(tr("test-only-greeting"), "test-only-greeting");
        use_strings("nl-NL", "test-only-greeting = Hallo { $name }\n");
        choose(None);
        assert_eq!(language(), "en-US", "no choice goes back to the system's");
        use_strings("nl-NL", "test-only-greeting = Hallo { $name }\n");
        choose(Some("en-US"));
        assert_eq!(language(), "en-US");
        assert!(is_right_to_left("ar-EG") && !is_right_to_left("de"));
    }

    #[test]
    fn the_system_s_languages_are_tried_in_order_by_tag_and_then_by_language() {
        let available = ["en-US", "es", "ja", "pt-BR", "de", "fr"];
        let best = |preferred: &[&str]| best(preferred.iter().map(|t| (*t).to_owned()), &available);
        assert_eq!(best(&["es-MX", "en-US"]), Some("es"), "one translation for every region");
        assert_eq!(best(&["pt-PT"]), Some("pt-BR"), "the language the app has, from another region");
        assert_eq!(best(&["en-GB", "de-DE"]), Some("en-US"), "English is a language like the others, when preferred");
        assert_eq!(best(&["nl-NL", "fr-BE", "en-US"]), Some("fr"), "the next one, when the app lacks the first");
        assert_eq!(best(&["ja_JP"]), Some("ja"), "as POSIX writes it");
        assert_eq!(best(&["C", "", "not a tag", "de"]), Some("de"), "what isn't a tag is passed over");
        assert_eq!(best(&["ko-KR"]), None);
        assert_eq!(best(&[]), None);
        // The same tag wins over an earlier row of the same language.
        assert_eq!(super::best(["pt-PT".to_owned()], &["pt-BR", "pt-PT"]), Some("pt-PT"));
    }

    #[test]
    fn han_characters_take_the_forms_of_the_ui_s_language_or_the_first_preferred_that_has_them() {
        let han = |tags: &[&str]| han_among(tags.iter().map(|t| (*t).to_owned()));
        assert_eq!(han(&["ja", "zh-CN", "ja-JP"]).as_deref(), Some("ja"), "the UI's comes first");
        assert_eq!(han(&["en-US", "de-DE", "zh-TW", "ja-JP"]).as_deref(), Some("zh-TW"), "with its region, which decides the forms too");
        assert_eq!(han(&["en-US", "C", "es-MX"]), None);
    }

    /// Message `key` in English, read from the English bundle alone.
    fn english_of(key: &str) -> String {
        let bundle = english();
        let mut errors = Vec::new();
        bundle.format_pattern(bundle.get_message(key).unwrap().value().unwrap(), None, &mut errors).into_owned()
    }

    #[test]
    fn arguments_are_filled_in_and_unknown_keys_show_as_themselves() {
        assert_eq!(tr_args("action-undo-named", &[("what", FluentValue::from("Rename project"))]), "Undo Rename project");
        assert_eq!(tr("no-such-key"), "no-such-key");
        assert_eq!(command_title("align.run", "Align frames"), "Align frames", "the registry's English is the fallback");
        assert_eq!(command_help("align.run", "Aligns the frames."), "Aligns the frames.");
    }
}
