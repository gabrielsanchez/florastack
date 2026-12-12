//! The system's fonts, for the characters egui's bundled ones lack: file and project names in any script, and the UI in
//! Japanese. egui asks a [`FontProvider`] for a font the first time it meets such a character and keeps the font from
//! then on; the provider here is egui's own (`egui_system_font_provider`, which asks DirectWrite, Core Text or
//! fontconfig), with what Chinese, Japanese and Korean text needs besides:
//!
//! - The letterforms of one language. The same Han character is drawn differently in Japanese and in Chinese, so the
//!   provider is set to the language the user reads ([`crate::i18n::han_language`]), and its font comes before any
//!   other that has Han characters ([`SystemFonts::prefer`]).
//! - Punctuation, the long-vowel mark and full-width forms, which Unicode gives no script of their own: egui's provider
//!   looks for them in the generic sans-serif, where they seldom are. They come from the font of the text around them.
//!
//! The browser build has none of this: there eframe draws the characters with the browser's own fonts, in the
//! letterforms of the browser's languages.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;

use egui::epaint::text::{FallbackRequest, FontInsert, FontProvider};
use egui::{FontFamily, FontId};
use egui_system_font_provider::SystemFontProvider;

/// A Han character that every Chinese, Japanese and Korean font has.
const HAN: char = '中';
/// A kana character that every Japanese font has.
const KANA: char = 'あ';

/// A character whose font also has `c`, when `c` is one of those that Chinese, Japanese and Korean fonts have and
/// Unicode counts to no script (punctuation, symbols, the long-vowel mark, full-width forms): a kana for the marks that
/// belong to kana, a Han character for the others.
fn companion(c: char) -> Option<char> {
    match c {
        '\u{3099}'..='\u{30FF}' | '\u{FF61}'..='\u{FF9F}' => Some(KANA),
        '\u{2000}'..='\u{2BFF}' | '\u{3000}'..='\u{33FF}' | '\u{FE10}'..='\u{FE6F}' | '\u{FF00}'..='\u{FFEF}' => Some(HAN),
        _ => None,
    }
}

/// The provider `P`, asked again with a [`companion`] for what it found no font for. A panic in it counts as finding
/// none: it reads whatever font files are installed, on a thread whose failure it passes on as a panic.
struct WithCompanions<P>(P);

impl<P: FontProvider> WithCompanions<P> {
    fn ask(&self, cluster: &str, family: &FontFamily) -> Option<FontInsert> {
        catch_unwind(AssertUnwindSafe(|| self.0.font_for(&FallbackRequest { cluster, family }))).unwrap_or_else(|_| {
            tracing::warn!("looking for a system font failed: {cluster:?} shows as a box");
            None
        })
    }
}

impl<P: FontProvider> FontProvider for WithCompanions<P> {
    fn font_for(&self, request: &FallbackRequest<'_>) -> Option<FontInsert> {
        self.ask(request.cluster, request.family).or_else(|| {
            let companion = companion(request.cluster.chars().next()?)?;
            // egui checks that the font has the character asked for, and draws the box when it doesn't.
            self.ask(companion.encode_utf8(&mut [0; 4]), request.family)
        })
    }
}

/// The system's fonts installed in an egui context, for one language's letterforms.
pub(crate) struct SystemFonts {
    /// The language whose forms Han characters take, or `None` for whichever font the system names first.
    language: Option<String>,
}

impl SystemFonts {
    /// Lets `ctx` draw the characters its fonts lack with the system's, from its next pass on, Han characters in the
    /// forms of `language`. The fonts are listed on a thread of their own; a character that needs them before that is
    /// done waits for it (under 0.1 s here).
    pub(crate) fn install(ctx: &egui::Context, language: Option<String>) -> SystemFonts {
        let provider = SystemFontProvider::new().with_locale(language.as_deref());
        ctx.set_font_providers(vec![Arc::new(WithCompanions(provider))]);
        SystemFonts { language }
    }

    /// Follows the UI to another language: installs the fonts again when Han characters take other forms in it.
    pub(crate) fn follow(&mut self, ctx: &egui::Context, language: Option<String>) {
        if self.language != language {
            *self = SystemFonts::install(ctx, language);
        }
    }

    /// Makes the language's font the first that Han characters are looked for in, at the start of every pass (once it
    /// is found, this is a lookup in a table). egui looks in the fonts it found already before it asks for another, so
    /// that otherwise a Korean file name, whose font has Han characters too, would decide the forms of the Japanese text
    /// after it. Without a language whose forms matter there is nothing to prefer, and nothing to wait for.
    ///
    /// Not as a font the provider installs up front, which egui would do by itself: it panics when it can't read one.
    pub(crate) fn prefer(&self, ctx: &egui::Context) {
        if self.language.is_some() {
            ctx.fonts_mut(|fonts| {
                for family in [FontFamily::Proportional, FontFamily::Monospace] {
                    fonts.has_glyph(&FontId::new(14.0, family), HAN);
                }
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use egui::FontData;
    use egui::epaint::text::FontsView;

    use super::*;

    /// Text that mixes what a Japanese font has: kanji, kana with the long-vowel mark, punctuation, full-width and
    /// half-width forms, and a squared unit.
    const JAPANESE: &str = "「花」の深度合成、カメラー・テスト。（Ａ１）～！㎜ｶﾞ";

    /// Draws `passes` in turn in one context with the system's fonts in the forms of `language`, with what each does
    /// after [`SystemFonts::prefer`], and gives what the last returns.
    fn last_pass<T>(language: Option<&str>, passes: &mut [&mut dyn FnMut(&mut FontsView<'_>) -> T]) -> T {
        let ctx = egui::Context::default();
        let fonts = SystemFonts::install(&ctx, language.map(str::to_owned));
        let mut last = None;
        for pass in passes {
            let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
                fonts.prefer(ui.ctx());
                last = Some(ui.fonts_mut(|f| pass(f)));
            });
            output.textures_delta.clear();
        }
        last.unwrap()
    }

    /// The font families of `family`'s fonts that have `c`, the one it is drawn with first.
    ///
    /// Families, not fonts: the provider names a font `system:<family>:<member>:<face>`, and the member is its place in
    /// a list of the family's files that fontique makes in a different order for every provider. On macOS, where every
    /// weight of Hiragino Sans is a file of its own, the same font has another name in another context.
    fn fonts_with(fonts: &mut FontsView<'_>, family: &FontFamily, c: char) -> Vec<String> {
        fonts.has_glyph(&FontId::new(14.0, family.clone()), c);
        let names = fonts.characters(family).get(&c).cloned().unwrap_or_default();
        names.iter().map(|name| font_family(name).to_owned()).collect()
    }

    /// The font family in a font's name, `system:<family>` of `system:<family>:<member>:<face>`, or the name itself.
    fn font_family(name: &str) -> &str {
        name.rsplitn(3, ':').nth(2).unwrap_or(name)
    }

    #[test]
    fn the_same_font_in_another_context_is_the_same_family() {
        assert_eq!(font_family("system:Hiragino Sans:9:0"), font_family("system:Hiragino Sans:0:0"));
        assert_eq!(font_family("system:Hiragino Sans:9:0"), "system:Hiragino Sans");
        assert_eq!(font_family("system:A:B:1:0"), "system:A:B", "a colon in the family's name");
        assert_eq!(font_family("NotoEmoji-Regular"), "NotoEmoji-Regular", "egui's own fonts");
    }

    /// Whether this machine has a font with `c`; records the skip when it doesn't.
    fn installed(c: char) -> bool {
        let provider = SystemFontProvider::new();
        let found = provider.font_for(&FallbackRequest { cluster: c.encode_utf8(&mut [0; 4]), family: &FontFamily::Proportional }).is_some();
        if !found {
            florastack_testkit::skip!(Font, "no font installed here has {c}");
        }
        found
    }

    #[test]
    fn what_has_no_script_comes_from_the_font_of_the_text_around_it() {
        let asked = Mutex::new(Vec::new());
        // Finds a font for Han and kana alone, as egui's provider does on Windows.
        let provider = WithCompanions(|request: &FallbackRequest<'_>| {
            asked.lock().unwrap().push(request.cluster.to_owned());
            let name = match request.cluster {
                "中" | "花" => "han",
                "あ" => "kana",
                _ => return None,
            };
            Some(FontInsert::new(name, FontData::from_static(&[]), Vec::new()))
        });
        let found = |cluster: &str| {
            asked.lock().unwrap().clear();
            let found = provider.font_for(&FallbackRequest { cluster, family: &FontFamily::Proportional }).map(|f| f.name);
            (found, asked.lock().unwrap().concat())
        };
        assert_eq!(found("花"), (Some("han".to_owned()), "花".to_owned()), "found at once");
        for mark in ["。", "「", "（", "！", "㎜", "※"] {
            assert_eq!(found(mark), (Some("han".to_owned()), format!("{mark}中")));
        }
        for mark in ["ー", "・", "ﾞ"] {
            assert_eq!(found(mark), (Some("kana".to_owned()), format!("{mark}あ")));
        }
        assert_eq!(found("ก"), (None, "ก".to_owned()), "no other script's characters");
        assert_eq!(found("\u{E000}"), (None, "\u{E000}".to_owned()), "nor one of private use");
    }

    #[test]
    fn a_provider_that_panics_finds_no_font() {
        let provider = WithCompanions(|_: &FallbackRequest<'_>| -> Option<FontInsert> { panic!("a font file it can't read") });
        for cluster in ["花", "。"] {
            assert!(provider.font_for(&FallbackRequest { cluster, family: &FontFamily::Proportional }).is_none());
        }
    }

    #[test]
    fn japanese_text_draws_whole_whichever_character_comes_first() {
        if !installed(KANA) {
            return;
        }
        for language in [None, Some("ja")] {
            for family in [FontFamily::Proportional, FontFamily::Monospace] {
                for c in JAPANESE.chars() {
                    let font = FontId::new(14.0, family.clone());
                    // In a context of its own, where no font that has it was found for another character before.
                    assert!(last_pass(language, &mut [&mut |fonts| fonts.has_glyph(&font, c)]), "{c} in {family:?}, for {language:?}");
                }
            }
        }
    }

    #[test]
    fn kanji_take_the_japanese_font_after_text_in_another_script() {
        if !installed(KANA) || !installed('한') {
            return;
        }
        for family in [FontFamily::Proportional, FontFamily::Monospace] {
            let alone = last_pass(Some("ja"), &mut [&mut |fonts| fonts_with(fonts, &family, KANA)]);
            let after = last_pass(Some("ja"), &mut [&mut |fonts| fonts_with(fonts, &family, '한'), &mut |fonts| fonts_with(fonts, &family, '直')]);
            assert_eq!(after.first(), alone.first(), "the kanji and the kana in one font");
        }
    }

    #[test]
    fn another_language_installs_its_own_font() {
        if !installed(KANA) {
            return;
        }
        let ctx = egui::Context::default();
        let mut fonts = SystemFonts::install(&ctx, None);
        fonts.follow(&ctx, Some("ja".to_owned()));
        assert_eq!(fonts.language.as_deref(), Some("ja"));
        let mut first = None;
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            fonts.prefer(ui.ctx());
            first = ui.fonts_mut(|f| fonts_with(f, &FontFamily::Proportional, '直')).first().cloned();
        });
        output.textures_delta.clear();
        assert_eq!(first, last_pass(Some("ja"), &mut [&mut |f| fonts_with(f, &FontFamily::Proportional, '直')]).first().cloned());
    }
}
