//! The user guide in other languages: `book/i18n/<tag>/`, one folder a language, each with its `language.toml` and a
//! `src/` that holds the translated pages (the introduction and the user guide's chapters) and the language's
//! `SUMMARY.md`. The developer guide and the references stay in English.
//!
//! A language's book is built from a copy of the English sources with its pages laid over them ([`stage`]), so that
//! its pages link to the others, the images and the English chapters exactly as the English pages do, and it is
//! written beside the English book, into `target/book/<tag>/`. Each translated page keeps the English heading IDs
//! (`## Umbral de contraste {#contrast-threshold}`), so that links and the app's "?" buttons find the same section in
//! every language, and starts with the hash of the English page it was translated from (`<!-- source: <hash> -->`):
//! when the English page changes, the build says so and shows the translation with a note that it is out of date.
//! `book/src/dev/translating.md` says how to translate.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use serde::Deserialize;

/// A language the user guide is translated into: `book/i18n/<tag>/language.toml`.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Language {
    /// Its tag, the folder's name: `es`, `pt-BR`.
    #[serde(skip)]
    pub tag: String,
    /// Its name in itself, for the language menu.
    pub name: String,
    /// The book's description in it, for the pages' metadata.
    pub description: String,
    /// A note under each page's title while no one who speaks the language has reviewed the translation; `{english}`
    /// stands for the English page's address.
    #[serde(default)]
    pub beta: Option<String>,
    /// The note shown instead on a page whose English has changed since it was translated, with `{english}` too.
    pub stale: String,
}

/// A translated page whose English page changed after it was translated.
#[derive(Debug, PartialEq, Eq)]
pub struct Stale {
    /// The page, relative to `src/`.
    pub page: String,
    /// The hash it was translated from, and the English page's now.
    pub was: String,
    pub now: String,
}

/// The folder of the translations, in the workspace at `root`.
pub fn folder(root: &Path) -> PathBuf {
    root.join("book").join("i18n")
}

/// The languages in `book/i18n/`, by tag.
pub fn languages(root: &Path) -> Result<Vec<Language>, String> {
    let dir = folder(root);
    let mut languages = Vec::new();
    for entry in std::fs::read_dir(&dir).map_err(|e| format!("cannot read {}: {e}", dir.display()))? {
        let path = entry.map_err(|e| format!("cannot read {}: {e}", dir.display()))?.path();
        if !path.is_dir() {
            continue;
        }
        let file = path.join("language.toml");
        let text = std::fs::read_to_string(&file).map_err(|e| format!("cannot read {}: {e}", file.display()))?;
        let mut language: Language = toml::from_str(&text).map_err(|e| format!("{}: {e}", file.display()))?;
        language.tag = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        languages.push(language);
    }
    languages.sort_by(|a, b| a.tag.cmp(&b.tag));
    Ok(languages)
}

/// The English pages a language translates, relative to `book/src/`: the introduction and the user guide.
pub fn translatable(english: &Path) -> Result<Vec<String>, String> {
    let mut pages = vec!["README.md".to_owned()];
    let user = english.join("user");
    for entry in std::fs::read_dir(&user).map_err(|e| format!("cannot read {}: {e}", user.display()))? {
        let name = entry.map_err(|e| format!("cannot read {}: {e}", user.display()))?.file_name().to_string_lossy().into_owned();
        if Path::new(&name).extension().is_some_and(|e| e.eq_ignore_ascii_case("md")) {
            pages.push(format!("user/{name}"));
        }
    }
    pages.sort();
    Ok(pages)
}

/// The files in `dir` and its folders, relative to it with `/` between folders.
pub fn files(dir: &Path) -> Result<Vec<String>, String> {
    let mut found = Vec::new();
    let mut pending = vec![dir.to_path_buf()];
    while let Some(at) = pending.pop() {
        for entry in std::fs::read_dir(&at).map_err(|e| format!("cannot read {}: {e}", at.display()))? {
            let path = entry.map_err(|e| format!("cannot read {}: {e}", at.display()))?.path();
            if path.is_dir() {
                pending.push(path);
            } else if let Ok(relative) = path.strip_prefix(dir) {
                found.push(relative.to_string_lossy().replace('\\', "/"));
            }
        }
    }
    found.sort();
    Ok(found)
}

/// The hash a translation records of the English page it was translated from: the first 12 hex digits of the
/// SHA-256 of its text, with Windows' line endings read as Unix's, so that a checkout's settings don't change it.
pub fn hash(english: &str) -> String {
    let digest = crate::sha256::hex_of(english.replace("\r\n", "\n").as_bytes());
    digest.get(..12).unwrap_or(&digest).to_owned()
}

/// The hash on a translated page's first line, `<!-- source: <hash> -->`.
pub fn source(translated: &str) -> Option<&str> {
    let first = translated.lines().next()?.trim();
    first.strip_prefix("<!-- source:")?.strip_suffix("-->").map(str::trim).filter(|h| !h.is_empty())
}

/// The address of the English page `page` (relative to `src/`) from the same page in a language's book, which is
/// one folder deeper: `../../user/install.html` from `user/install.md`.
pub fn english_url(page: &str) -> String {
    let up = "../".repeat(page.matches('/').count() + 1);
    let html = if page == "README.md" { "index.html".to_owned() } else { page.strip_suffix(".md").unwrap_or(page).to_owned() + ".html" };
    format!("{up}{html}")
}

/// `translated` as the book shows it: without its source line, and with `note` as a quotation under its title.
pub fn with_note(translated: &str, note: Option<&str>) -> String {
    let text = if source(translated).is_some() { translated.split_once('\n').map_or("", |(_, rest)| rest) } else { translated };
    let Some(note) = note else { return text.to_owned() };
    let mut out = String::with_capacity(text.len() + note.len() + 8);
    let mut placed = false;
    let mut fence = None;
    for line in text.split_inclusive('\n') {
        out.push_str(line);
        fence = next_fence(fence, line);
        if !placed && fence.is_none() && line.starts_with("# ") {
            out.push_str("\n> ");
            out.push_str(note);
            out.push('\n');
            placed = true;
        }
    }
    if !placed {
        out.insert_str(0, &format!("> {note}\n\n"));
    }
    out
}

/// Whether `line` opens or closes a fenced code block: the fence that is open after it, given the one open before.
fn next_fence(open: Option<String>, line: &str) -> Option<String> {
    let trimmed = line.trim_start();
    let marker: String = trimmed.chars().take_while(|c| *c == '`' || *c == '~').collect();
    let is_fence = marker.len() >= 3 && marker.chars().all(|c| c == marker.chars().next().unwrap_or('`'));
    match open {
        Some(fence) if is_fence && marker.starts_with(&fence) && trimmed.trim_end() == marker => None,
        Some(fence) => Some(fence),
        None if is_fence => Some(marker),
        None => None,
    }
}

/// mdBook's ID for a heading's text: lower case, spaces as hyphens, letters, digits, `-` and `_` kept, anything else
/// dropped; inline code, emphasis and links' targets are left out first.
pub fn heading_id(heading: &str) -> String {
    let mut text = String::new();
    let mut rest = heading;
    // A link's text stays and its target goes.
    while let Some(start) = rest.find("](") {
        text.push_str(rest.get(..start).unwrap_or_default());
        rest = rest.get(start..).and_then(|r| r.find(')').and_then(|end| r.get(end + 1..))).unwrap_or_default();
    }
    text.push_str(rest);
    text.chars()
        .filter_map(|c| match c {
            c if c.is_alphanumeric() || c == '_' || c == '-' => Some(c.to_ascii_lowercase()),
            c if c.is_whitespace() => Some('-'),
            _ => None,
        })
        .collect()
}

/// What a page and its translation must share.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Structure {
    /// Each heading's level and ID, in order: an explicit `{#id}`, or the one mdBook makes of its text, with `-1`,
    /// `-2` after a repeated one, as mdBook adds.
    pub headings: Vec<(usize, String)>,
    /// The fenced code blocks, fences included, in order.
    pub code: Vec<String>,
    /// The targets of the links and images, without their titles, sorted.
    pub links: Vec<String>,
}

/// The structure of the Markdown page `text`.
pub fn structure(text: &str) -> Structure {
    let mut structure = Structure::default();
    let mut seen: HashMap<String, usize> = HashMap::new();
    let mut fence: Option<String> = None;
    let mut block = String::new();
    for line in text.lines() {
        let was = fence.is_some();
        fence = next_fence(fence, line);
        if was || fence.is_some() {
            block.push_str(line.trim_end());
            block.push('\n');
            if fence.is_none() {
                structure.code.push(std::mem::take(&mut block));
            }
            continue;
        }
        let hashes = line.chars().take_while(|c| *c == '#').count();
        if (1..=6).contains(&hashes) && line.get(hashes..).is_some_and(|r| r.starts_with(' ')) {
            let heading = line.get(hashes..).unwrap_or_default().trim();
            let id = match heading.rsplit_once("{#") {
                Some((_, id)) if heading.ends_with('}') => id.trim_end_matches('}').to_owned(),
                _ => {
                    let id = heading_id(heading);
                    let count = seen.entry(id.clone()).or_insert(0);
                    *count += 1;
                    if *count > 1 { format!("{id}-{}", *count - 1) } else { id }
                }
            };
            structure.headings.push((hashes, id));
        }
        let mut rest = line;
        while let Some(start) = rest.find("](") {
            let after = rest.get(start + 2..).unwrap_or_default();
            let Some(end) = after.find(')') else { break };
            // The target without its title (`(url "title")`), which is translated.
            let target = after.get(..end).unwrap_or_default();
            structure.links.push(target.split_whitespace().next().unwrap_or_default().to_owned());
            rest = after.get(end + 1..).unwrap_or_default();
        }
    }
    structure.links.sort();
    structure
}

/// What `translated`, the translation of the English page `page`, doesn't share with it, `english`: its headings by
/// level and ID, its code blocks or its links' targets, said for `tag`'s translator.
pub fn compare(tag: &str, page: &str, english: &str, translated: &str) -> Result<(), String> {
    let (a, b) = (structure(english), structure(translated));
    let file = format!("book/i18n/{tag}/src/{page}");
    if b.headings != a.headings {
        let at = a.headings.iter().zip(&b.headings).position(|(x, y)| x != y).unwrap_or(a.headings.len().min(b.headings.len()));
        return Err(format!(
            "{file}: its headings differ from book/src/{page}'s at heading {}: {:?} in English, {:?} here (each heading keeps the English \
             one's level and ID, `## … {{#id}}`)",
            at + 1,
            a.headings.get(at),
            b.headings.get(at)
        ));
    }
    if b.code != a.code {
        return Err(format!("{file}: its code blocks differ from book/src/{page}'s, which stay as they are"));
    }
    if b.links != a.links {
        let only = |x: &[String], y: &[String]| x.iter().filter(|l| !y.contains(l)).cloned().collect::<Vec<_>>();
        return Err(format!(
            "{file}: its links' and images' targets differ from book/src/{page}'s: {:?} only in English, {:?} only here",
            only(&a.links, &b.links),
            only(&b.links, &a.links)
        ));
    }
    Ok(())
}

/// The targets of `SUMMARY.md`'s entries, in order.
pub fn summary_targets(summary: &str) -> Vec<String> {
    summary.lines().filter_map(|line| line.split_once("](").and_then(|(_, rest)| rest.split(')').next())).map(str::to_owned).collect()
}

/// The book's `book.toml` for `language`: the English one's, in its language and with its description, and without
/// the "Suggest an edit" link, whose address would be the English page's for the chapters it doesn't translate.
pub fn book_toml(english: &str, language: &Language) -> Result<String, String> {
    let mut table: toml::Table = toml::from_str(english).map_err(|e| format!("book/book.toml: {e}"))?;
    let book = table.get_mut("book").and_then(toml::Value::as_table_mut).ok_or("book/book.toml has no [book]")?;
    book.insert("language".into(), language.tag.clone().into());
    book.insert("description".into(), language.description.clone().into());
    if let Some(html) =
        table.get_mut("output").and_then(toml::Value::as_table_mut).and_then(|o| o.get_mut("html")).and_then(toml::Value::as_table_mut)
    {
        html.remove("edit-url-template");
    }
    toml::to_string(&table).map_err(|e| format!("cannot write the {} book.toml: {e}", language.tag))
}

/// Copies the files of `from` into `to`, folders and all.
fn copy_dir(from: &Path, to: &Path) -> Result<(), String> {
    for file in files(from)? {
        let target = to.join(&file);
        if let Some(parent) = target.parent() {
            std::fs::create_dir_all(parent).map_err(|e| format!("cannot create {}: {e}", parent.display()))?;
        }
        std::fs::copy(from.join(&file), &target).map_err(|e| format!("cannot copy {file} into {}: {e}", to.display()))?;
    }
    Ok(())
}

/// Lays `language`'s book out in `stage`, for mdBook to build: the English book's sources with the translated pages
/// over them, each with its note, and the English book's settings and scripts. Says which pages are out of date.
pub fn stage(root: &Path, language: &Language, stage: &Path) -> Result<Vec<Stale>, String> {
    let book = root.join("book");
    let english = book.join("src");
    let translated = folder(root).join(&language.tag).join("src");
    if stage.exists() {
        std::fs::remove_dir_all(stage).map_err(|e| format!("cannot empty {}: {e}", stage.display()))?;
    }
    copy_dir(&english, &stage.join("src"))?;
    let settings = std::fs::read_to_string(book.join("book.toml")).map_err(|e| format!("cannot read book/book.toml: {e}"))?;
    std::fs::write(stage.join("book.toml"), book_toml(&settings, language)?)
        .map_err(|e| format!("cannot write the {} book.toml: {e}", language.tag))?;
    // The language menu, which book.toml names.
    std::fs::copy(book.join("languages.js"), stage.join("languages.js")).map_err(|e| format!("cannot copy book/languages.js: {e}"))?;
    let pages = translatable(&english)?;
    let summary = |dir: &Path| {
        std::fs::read_to_string(dir.join("SUMMARY.md")).map(|s| summary_targets(&s)).map_err(|e| format!("cannot read {}: {e}", dir.display()))
    };
    if summary(&translated)? != summary(&english)? {
        return Err(format!("book/i18n/{}/src/SUMMARY.md doesn't list book/src/SUMMARY.md's chapters in their order", language.tag));
    }
    let mut older = Vec::new();
    for page in files(&translated)? {
        let text = std::fs::read_to_string(translated.join(&page)).map_err(|e| format!("cannot read book/i18n/{}/src/{page}: {e}", language.tag))?;
        let out = if page == "SUMMARY.md" {
            text
        } else {
            if !pages.contains(&page) {
                return Err(format!("book/i18n/{}/src/{page} translates no page of the user guide", language.tag));
            }
            let was = source(&text)
                .ok_or_else(|| format!("book/i18n/{}/src/{page} doesn't start with its `<!-- source: <hash> -->` line", language.tag))?;
            let original = std::fs::read_to_string(english.join(&page)).map_err(|e| format!("cannot read book/src/{page}: {e}"))?;
            let now = hash(&original);
            let note = if was == now {
                compare(&language.tag, &page, &original, &text)?;
                language.beta.as_deref()
            } else {
                older.push(Stale { page: page.clone(), was: was.to_owned(), now: now.clone() });
                Some(language.stale.as_str())
            };
            with_note(&text, note.map(|n| n.replace("{english}", &english_url(&page))).as_deref())
        };
        std::fs::write(stage.join("src").join(&page), out).map_err(|e| format!("cannot write {page} into {}: {e}", stage.display()))?;
    }
    Ok(older)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_page_s_parts() {
        assert_eq!(heading_id("1. Add the frames"), "1-add-the-frames");
        assert_eq!(heading_id("Aperture: don't stop down to gain depth"), "aperture-dont-stop-down-to-gain-depth");
        assert_eq!(heading_id("Lightroom Classic (Windows and macOS)"), "lightroom-classic-windows-and-macos");
        assert_eq!(heading_id("The `stack.run` command"), "the-stackrun-command");
        assert_eq!(heading_id("See [the guide](x.md#y)"), "see-the-guide");
        let page = "<!-- source: 0123456789ab -->\n# Title\n\nText [a](b.md \"Title\") and ![i](../images/x.webp).\n\n## Same\n\n```sh\n# not a heading [x](y)\n```\n\n## Same\n\n### Umbral {#contrast-threshold}\n";
        assert_eq!(source(page), Some("0123456789ab"));
        assert_eq!(source("# Title"), None);
        let s = structure(page);
        assert_eq!(s.headings, [(1, "title".into()), (2, "same".into()), (2, "same-1".into()), (3, "contrast-threshold".into())]);
        assert_eq!(s.code, ["```sh\n# not a heading [x](y)\n```\n"]);
        assert_eq!(s.links, ["../images/x.webp", "b.md"]);
        assert_eq!(summary_targets("# Summary\n\n[Intro](README.md)\n- [A](user/a.md)\n# Part\n"), ["README.md", "user/a.md"]);
    }

    #[test]
    fn a_translation_that_strays_is_named() {
        let english = "# Title\n\n## Part\n\n[a](a.md)\n\n```sh\nrun\n```\n";
        assert_eq!(compare("es", "p.md", english, "# Título {#title}\n\n## Parte {#part}\n\n[a](a.md)\n\n```sh\nrun\n```\n"), Ok(()));
        let heading = compare("es", "p.md", english, "# Título {#title}\n\n## Parte\n\n[a](a.md)\n\n```sh\nrun\n```\n").unwrap_err();
        assert!(heading.contains("heading 2") && heading.contains("\"part\"") && heading.contains("\"parte\""), "{heading}");
        let code = compare("es", "p.md", english, "# T {#title}\n\n## P {#part}\n\n[a](a.md)\n\n```sh\ncorre\n```\n").unwrap_err();
        assert!(code.contains("code blocks"), "{code}");
        let link = compare("es", "p.md", english, "# T {#title}\n\n## P {#part}\n\n[a](b.md)\n\n```sh\nrun\n```\n").unwrap_err();
        assert!(link.contains("[\"a.md\"] only in English") && link.contains("[\"b.md\"] only here"), "{link}");
    }

    #[test]
    fn a_note_goes_under_the_title() {
        let page = "<!-- source: 0123456789ab -->\n```\n# code\n```\n# Title\n\nText.\n";
        assert_eq!(with_note(page, Some("Beta: see [it](x).")), "```\n# code\n```\n# Title\n\n> Beta: see [it](x).\n\nText.\n");
        assert_eq!(with_note(page, None), "```\n# code\n```\n# Title\n\nText.\n");
        assert_eq!(with_note("Text.\n", Some("N")), "> N\n\nText.\n");
        assert_eq!(english_url("README.md"), "../index.html");
        assert_eq!(english_url("user/install.md"), "../../user/install.html");
        assert_eq!(hash("a\r\nb\n"), hash("a\nb\n"));
        assert_eq!(hash("a").len(), 12);
    }

    #[test]
    fn a_language_s_settings() {
        let english = "[book]\ntitle = \"T\"\nlanguage = \"en\"\n\n[output.html]\ngit-repository-url = \"g\"\nedit-url-template = \"e/{path}\"\n";
        let language = Language { tag: "es".into(), name: "Español".into(), description: "D".into(), beta: None, stale: String::new() };
        let toml: toml::Table = toml::from_str(&book_toml(english, &language).unwrap()).unwrap();
        assert_eq!(toml["book"]["language"].as_str(), Some("es"));
        assert_eq!(toml["book"]["description"].as_str(), Some("D"));
        assert_eq!(toml["book"]["title"].as_str(), Some("T"));
        assert!(toml["output"]["html"].get("edit-url-template").is_none());
        assert_eq!(toml["output"]["html"]["git-repository-url"].as_str(), Some("g"));
    }

    /// Every language translates the whole user guide, page for page: the same headings with the same IDs, the same
    /// code, the same links and images, and the same chapters in its summary, in the same order. A page whose English
    /// changed after it was translated is only listed: the book shows it with a note until it is translated again.
    #[test]
    fn every_translation_follows_the_english_book() {
        let root = crate::workspace_root().unwrap();
        let english = root.join("book/src");
        let pages = translatable(&english).unwrap();
        let menu = std::fs::read_to_string(root.join("book/languages.js")).unwrap();
        let languages = languages(&root).unwrap();
        assert!(!languages.is_empty());
        for language in languages {
            let tag = &language.tag;
            assert!(menu.contains(&format!("[\"{tag}\", \"{}\"]", language.name)), "book/languages.js doesn't list {tag} as {}", language.name);
            let dir = folder(&root).join(tag).join("src");
            let mut expected = pages.clone();
            expected.push("SUMMARY.md".into());
            expected.sort();
            assert_eq!(files(&dir).unwrap(), expected, "book/i18n/{tag}/src should translate the introduction and every page of the user guide");
            let summary = |p: &Path| summary_targets(&std::fs::read_to_string(p.join("SUMMARY.md")).unwrap());
            assert_eq!(summary(&dir), summary(&english), "book/i18n/{tag}/src/SUMMARY.md lists the chapters of book/src/SUMMARY.md in their order");
            // Laid out as the book is built, which checks the rest.
            let scratch = std::env::temp_dir().join(format!("florastack-book-test-{tag}-{}", std::process::id()));
            let staged = stage(&root, &language, &scratch);
            let _ = std::fs::remove_dir_all(&scratch);
            staged.unwrap();
            for page in &pages {
                let original = std::fs::read_to_string(english.join(page)).unwrap();
                let translated = std::fs::read_to_string(dir.join(page)).unwrap();
                let Some(was) = source(&translated) else {
                    panic!("book/i18n/{tag}/src/{page} doesn't start with <!-- source: {} -->", hash(&original))
                };
                if was != hash(&original) {
                    eprintln!("book/i18n/{tag}/src/{page} is out of date: the English page changed");
                    continue;
                }
                if let Err(e) = compare(tag, page, &original, &translated) {
                    panic!("{e}");
                }
            }
        }
    }
}
