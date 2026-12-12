# Translating the app

The desktop app's strings are Fluent messages ([Project Fluent](https://projectfluent.org/)) in
`apps/florastack/locales/<language>/florastack.ftl`, compiled into the app. English (`en-US`) is the reference: every
message the app shows is there, and a test fails when the code uses a key the file lacks or the file has a message the
code never names.

## Adding a language

1. Copy `apps/florastack/locales/en-US/florastack.ftl` to `apps/florastack/locales/<tag>/florastack.ftl`, where
   `<tag>` is the language's BCP 47 tag: the language alone (`de`, `fr`, `es`) when one translation serves every
   region, with the region (`pt-BR`) when it doesn't.
2. Translate the messages' values; keep the keys, the `{ $argument }` placeholders and the selectors' variants
   (`[one]`, `*[other]`), adding the variants your language's plural rules need. A language that counts 0 with the
   singular, such as French and Portuguese, writes "one file" as an exact `[1]` variant, so that none reads "0 files";
   one without plural forms, such as Japanese, keeps `*[other]` alone.
3. Add a row to `LANGUAGES` in `apps/florastack/src/i18n.rs`, after English: the tag, the language's name in itself,
   whether it is `beta`, and `include_str!` of the new file. A translation is beta, and the lists say so, until
   someone who speaks the language has reviewed it.
4. Add the messages of `apps/florastack/locales/en-US/engine.ftl` to your file, translated (below).
5. Head your file with a glossary of the terms you settled on (frame, stack, output, the methods, the brushes), and how
   the translation addresses the user, as the Spanish one does: the app has about a thousand messages, and whoever
   corrects one later has to find the same words.
6. Run `cargo test -p florastack --lib i18n`. It checks that every file parses, has only messages the English files have
   and says which it lacks (below), that a message fills in the same arguments and ends in "…" where the English one
   does, and that egui's bundled fonts have its characters, unless the language is written with Han characters.
7. Run `cargo test -p florastack --test layout`: it shows every tab in every language and fails when a text widens the
   settings panel, which then takes room from the viewer. Shorten that text, or let its row wrap.
8. Look at every tab in the language:

   ```sh
   cargo build -p florastack
   python scripts/readme_screenshots.py --language es --tabs stack,retouch,adjust,export,batch,capture --out some/folder --format png
   ```

To correct a translation, edit its `florastack.ftl` and run the same test.

## Translating the guide

The guide's introduction and user guide (`book/src/README.md` and `book/src/user/`) are translated too, into Spanish,
Portuguese (Brazil), French, German and Japanese (`book/i18n/<tag>/`); the developer guide and the references stay in English. A language's folder holds:

- `language.toml`: the language's name in itself, for the language menu, the book's description, and the two notes a
  page shows under its title: `beta` while no one who speaks the language has reviewed the translation (leave it out
  once someone has), and `stale` on a page whose English changed after it was translated. `{english}` in them is the
  address of the English page.
- `src/SUMMARY.md`: the chapters of `book/src/SUMMARY.md`, in their order, with translated titles; the chapters that
  aren't translated keep their English titles and are the English pages in that language's book.
- `src/README.md` and `src/user/*.md`: every page of the introduction and the user guide.

`cargo xtask book` builds each language's book from a copy of the English sources with its pages over them, into
`target/book/<tag>/` beside the English book, and checks their links with the English book's. The menu bar of every
page has a language menu (`book/languages.js`), which opens the same page in another language. The app's "?" help
windows show the Stack tab's page in the UI's language: `TRANSLATED` in `apps/florastack/src/help.rs` lists the pages
it builds in.

A translated page follows its English page closely, which `cargo xtask book` and a test of xtask check:

- Its first line records the English page it was translated from, as the first 12 hex digits of the SHA-256 of its
  text (with Unix line endings): `<!-- source: 15a044813917 -->`. When the English page changes, the build lists the
  translations it leaves out of date, with the hash to record once they are brought up to date, and shows them with
  the `stale` note meanwhile. `git log -p book/src/<page>` shows what changed.
- Every heading keeps the English heading's level and ID, written after it: `## Umbral de contraste
  {#contrast-threshold}`. Links between pages, links from other languages' pages and the app's "?" buttons then find
  the same section in every language.
- Code blocks stay exactly as they are, comments included, and every link and image keeps its target; their text, alt
  text and titles are translated. A link to a page the language doesn't translate leads to the English page, and says
  so: "(en inglés)".
- Buttons, menus and settings are named as the app shows them in that language, from its `florastack.ftl`, and the
  same glossary applies. Names the engine gives (`Pyramid`, "Layer 1") and the engine's messages stay in English, as
  the app shows them.
- French puts a no-break space (U+00A0) before `:`, `;`, `?` and `!` and inside « », as the app's strings do.
  Japanese paragraphs aren't wrapped, since a line break shows as a space, and a bold label has a space on each
  side where punctuation touches it, or Markdown leaves its asterisks.

To add a language, copy `book/i18n/es/` to `book/i18n/<tag>/`, with the app's tag for the language, translate its
`language.toml` and pages, add the language to `book/languages.js`, and add its Stack tab page to `TRANSLATED`.

## Messages a translation lacks

A translation need not be complete: a message it lacks shows in English. It says so with a comment line for each, so
that none is lacking unnoticed:

```ftl
# Untranslated: action-new-thing
```

If you add an English message, or a command, and don't speak the app's other languages, add these lines at the end of
their files: the test that fails prints them. If you change what an English message says, replace its translations with
these lines too, or correct them. A translator searches for `Untranslated:`, translates those messages and removes the
lines; the test also fails on a line whose message is there.

## What the engine says

The engine speaks English to every client, the command line and scripts included. The app shows its texts in the UI's
language where the translation has a message for them:

| Text | Messages |
|---|---|
| A command's title, summary and help text, and the undo steps, named by the titles | `command-<name>-title`, `-summary`, `-help`, the name's dot written as a hyphen (`command-align-run-title`) |
| A job's stage, beside its progress | `stage-<title>` (`stage-aligning-frames`) |
| A built-in preset | `built-in-<id>-name`, `-description` |
| An error | `error-<code>`: a sentence that says what kind of error it is, shown before the engine's message, whose details stay in English |

`apps/florastack/locales/en-US/engine.ftl` lists them all in English, but for the help texts, which the app's own
translations leave in English. The app doesn't read that file. It is generated from the engine, and a test fails when it
is out of date: `cargo xtask book --update-reference` writes it again, after a change to a command's title or summary, a
stage or a preset.

What a project holds keeps the name it was made with, whatever the language: outputs (`Pyramid`), slabs and retouch
layers.

## Choosing the language

The language is chosen in **View > Language** or **File > Preferences > Appearance** and takes effect at once; the app
remembers it. Until one is chosen, the app follows the system: the first of the languages the user prefers there that
the app has, by its tag or else by its language alone (Spanish for `es-MX`), and English when it has none of them.
Tests and the offscreen app (`--headless`) don't read the system's languages, and are in English on every machine, but for
an offscreen app started with another `--language`.

## Characters the bundled fonts lack

egui's bundled fonts have Latin, Greek and Cyrillic letters. The app draws every other character, in translations and in
file names alike, with the system's fonts (`apps/florastack/src/fonts.rs`): egui asks for one the first time it meets
such a character. Chinese, Japanese and Korean draw the same Han character differently, so the app asks for the UI's
language when it is one of them, and else for the first of them among the languages the user prefers in the system. A
character that no installed font has shows as a box.

In the browser, eframe draws these characters with the browser's fonts, and the browser's own languages decide the
forms: a Chrome that prefers English and Chinese shows Chinese ones even with the app in Japanese, since the canvas
that eframe draws them on isn't part of the page and doesn't take its `lang`.

The app's tests draw with the bundled fonts alone, and fail on a character those lack. One that shows Japanese, the
language list's 日本語 included, calls `japanese_fonts` (`apps/florastack/tests/common`), which draws with the system's
fonts as the window does and records `skip!(Font, ...)` where none installed has Japanese. The offscreen app uses the
system's fonts, as the window does.

Languages written right to left get Unicode isolation marks around the values filled into messages.
