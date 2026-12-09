//! Shared building blocks: text styles, buttons, cards, badges, inputs and the page frame.

use rune::{El, Icon, TextEdit, TextStyle, Tx, col, el, icon, row, text};
use rune_kit::TextInput;
use rune_kit::{Kit, PaletteFocus, PaletteSeed};

use crate::app::State;
use crate::i18n::{self, Lang};
use crate::theme::{Pal, pal};

pub const H1: TextStyle = TextStyle::new(22.0, 700.0);
pub const H2: TextStyle = TextStyle::new(15.5, 650.0);
pub const H3: TextStyle = TextStyle::new(13.5, 600.0);
pub const BODY: TextStyle = TextStyle::new(13.5, 400.0);
pub const LABEL: TextStyle = TextStyle::new(12.5, 500.0);
pub const SMALL: TextStyle = TextStyle::new(12.0, 400.0);
pub const STAT: TextStyle = TextStyle::new(28.0, 700.0);
pub const MONO: TextStyle = TextStyle::new(12.0, 400.0).mono();

/// What a view needs to draw: the palette, the kit (for inputs) and the language.
pub struct Ui {
    pub p: Pal,
    pub k: Kit,
    pub lang: Lang,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    Neutral,
    Accent,
    Ok,
    Warn,
    Danger,
    Info,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Primary,
    Secondary,
    Ghost,
    Danger,
}

impl Ui {
    pub fn new(dark: bool, lang: Lang) -> Ui {
        let p = pal(dark);
        let k = Kit::from_palette_focus(
            PaletteSeed { bg: p.bg, fg: p.text, accent: p.accent },
            PaletteFocus::Accent,
        );
        Ui { p, k, lang }
    }

    pub fn t(&self, key: &'static str) -> &'static str {
        i18n::tr(self.lang, key)
    }

    /// Digits in the active language's numerals.
    pub fn num(&self, s: impl AsRef<str>) -> String {
        i18n::digits(self.lang, s.as_ref())
    }

    /// Isolate left-to-right text (paths, URLs, ports) so it keeps its order inside Persian lines.
    pub fn ltr(&self, s: impl AsRef<str>) -> String {
        format!("\u{2066}{}\u{2069}", s.as_ref())
    }

    pub fn tone(&self, tone: Tone) -> (rune::Color, rune::Color) {
        let p = &self.p;
        match tone {
            Tone::Neutral => (p.muted, p.hover),
            Tone::Accent => (p.accent, p.accent_soft),
            Tone::Ok => (p.ok, p.ok_soft),
            Tone::Warn => (p.warn, p.warn_soft),
            Tone::Danger => (p.danger, p.danger_soft),
            Tone::Info => (p.info, p.info_soft),
        }
    }

    // ── text ────────────────────────────────────────────────────────────────────────────────

    pub fn h1(&self, s: impl Into<String>) -> El {
        text(s).font(H1).color(self.p.text)
    }

    pub fn h2(&self, s: impl Into<String>) -> El {
        text(s).font(H2).color(self.p.text)
    }

    pub fn body(&self, s: impl Into<String>) -> El {
        text(s).font(BODY).color(self.p.text)
    }

    pub fn muted(&self, s: impl Into<String>) -> El {
        text(s).font(BODY).color(self.p.muted)
    }

    pub fn small(&self, s: impl Into<String>) -> El {
        text(s).font(SMALL).color(self.p.muted)
    }

    pub fn mono(&self, s: impl Into<String>) -> El {
        text(s).font(MONO).color(self.p.text)
    }

    // ── surfaces ────────────────────────────────────────────────────────────────────────────

    pub fn card(&self) -> El {
        col()
            .fill(self.p.surface)
            .border(1.0, self.p.border)
            .radius(12.0)
            .padding(16.0)
            .gap(12.0)
    }

    pub fn divider(&self) -> El {
        el().w_full().h(1.0).fill(self.p.border)
    }

    pub fn dot(&self, tone: Tone) -> El {
        el().size(8.0, 8.0).radius(4.0).fill(self.tone(tone).0)
    }

    pub fn badge(&self, label: impl Into<String>, tone: Tone) -> El {
        let (fg, bg) = self.tone(tone);
        row()
            .h(22.0)
            .px(8.0)
            .center()
            .radius(11.0)
            .fill(bg)
            .child(text(label).font(SMALL).color(fg))
    }

    pub fn status_badge(&self, running: bool) -> El {
        let (tone, key) = if running { (Tone::Ok, "c.running") } else { (Tone::Neutral, "c.stopped") };
        let (fg, bg) = self.tone(tone);
        row()
            .h(22.0)
            .px(8.0)
            .gap(6.0)
            .center()
            .radius(11.0)
            .fill(bg)
            .child(self.dot(tone))
            .child(text(self.t(key)).font(SMALL).color(fg))
    }

    /// A rounded square holding an icon, tinted by tone.
    pub fn icon_tile(&self, glyph: &'static Icon, tone: Tone, size: f32) -> El {
        let (fg, bg) = self.tone(tone);
        el().size(size, size)
            .radius(size * 0.3)
            .fill(bg)
            .center()
            .child(icon(glyph, size * 0.5).color(fg))
    }

    // ── controls ────────────────────────────────────────────────────────────────────────────

    pub fn button(
        &self,
        key: impl Into<String>,
        label: &str,
        glyph: Option<&'static Icon>,
        kind: Kind,
        on: impl Fn(&mut State, &mut Tx) + 'static,
    ) -> El {
        let p = &self.p;
        let (fg, bg, hover, border) = match kind {
            Kind::Primary => (p.on_accent, p.accent, p.accent_hover, None),
            Kind::Secondary => (p.text, p.surface_hi, p.hover, Some(p.border)),
            Kind::Ghost => (p.muted, rune::Color::TRANSPARENT, p.hover, None),
            Kind::Danger => (p.danger, p.danger_soft, p.danger_soft, None),
        };
        let mut b = row()
            .key(key)
            .role("button")
            .label(label.to_string())
            .h(34.0)
            .px(14.0)
            .gap(8.0)
            .center()
            .radius(8.0)
            .fill(bg)
            .hover(hover)
            .focusable(true)
            .on_press_tx(on);
        if let Some(c) = border {
            b = b.border(1.0, c);
        }
        if let Some(g) = glyph {
            b = b.child(icon(g, 16.0).color(fg));
        }
        if !label.is_empty() {
            b = b.child(text(label.to_string()).font(LABEL).color(fg));
        }
        b
    }

    pub fn icon_button(
        &self,
        key: impl Into<String>,
        label: &str,
        glyph: &'static Icon,
        on: impl Fn(&mut State, &mut Tx) + 'static,
    ) -> El {
        row()
            .key(key)
            .role("button")
            .label(label.to_string())
            .size(32.0, 32.0)
            .center()
            .radius(8.0)
            .hover(self.p.hover)
            .focusable(true)
            .on_press_tx(on)
            .child(icon(glyph, 17.0).color(self.p.muted))
    }

    /// A single-line field for paths and other left-to-right values: it never flips to RTL.
    pub fn input_ltr(
        &self,
        key: &'static str,
        edit: &TextEdit,
        placeholder: &str,
        glyph: Option<&'static Icon>,
        field: fn(&mut State) -> &mut TextEdit,
    ) -> El {
        self.input_dir(key, edit, placeholder, glyph, field, false)
    }

    /// A single-line text field with an optional placeholder and leading icon.
    pub fn input(
        &self,
        key: &'static str,
        edit: &TextEdit,
        placeholder: &str,
        glyph: Option<&'static Icon>,
        field: fn(&mut State) -> &mut TextEdit,
    ) -> El {
        self.input_dir(key, edit, placeholder, glyph, field, self.lang.is_rtl())
    }

    fn input_dir(
        &self,
        key: &'static str,
        edit: &TextEdit,
        placeholder: &str,
        glyph: Option<&'static Icon>,
        field: fn(&mut State) -> &mut TextEdit,
        rtl: bool,
    ) -> El {
        let mut input = TextInput::new(edit)
            .placeholder(placeholder.to_string())
            .label(placeholder.to_string())
            .text_style(BODY)
            .on_edit(field);
        if let Some(g) = glyph {
            input = input.leading_icon(g);
        }
        if rtl {
            input = input.dir(rune::Direction::Rtl);
        }
        input.build(&self.k).key(key)
    }

    /// A labelled form field.
    pub fn field(&self, label: &str, body: El) -> El {
        col().w_full().gap(6.0).child(text(label.to_string()).font(LABEL).color(self.p.muted)).child(body.w_full())
    }

    pub fn toggle(&self, key: impl Into<String>, on: bool, set: impl Fn(&mut State, &mut Tx) + 'static) -> El {
        let p = &self.p;
        let knob = el().size(18.0, 18.0).radius(9.0).fill(rune::Color::WHITE);
        let track = row()
            .key(key)
            .role("switch")
            .w(40.0)
            .h(24.0)
            .px(3.0)
            .center_y()
            .radius(12.0)
            .fill(if on { p.accent } else { p.surface_hi })
            .border(1.0, if on { p.accent } else { p.border })
            .focusable(true)
            .on_press_tx(set);
        if on { track.justify_end().child(knob) } else { track.child(knob) }
    }

    /// A row of mutually exclusive options.
    pub fn segmented<T: Copy + PartialEq + 'static>(
        &self,
        key: &'static str,
        options: &[(T, String)],
        current: T,
        on: fn(&mut State, T),
    ) -> El {
        let p = &self.p;
        let mut r = row().gap(2.0).padding(3.0).radius(10.0).fill(p.surface_hi).border(1.0, p.border);
        for (i, (value, label)) in options.iter().enumerate() {
            let value = *value;
            let active = value == current;
            r = r.child(
                row()
                    .key(format!("{key}-{i}"))
                    .role("button")
                    .label(label.clone())
                    .h(28.0)
                    .px(12.0)
                    .center()
                    .radius(7.0)
                    .fill(if active { p.surface } else { rune::Color::TRANSPARENT })
                    .hover(if active { p.surface } else { p.hover })
                    .focusable(true)
                    .on_press(move |s: &mut State| on(s, value))
                    .child(text(label.clone()).font(LABEL).color(if active { p.text } else { p.muted })),
            );
        }
        r
    }

    // ── page frame ──────────────────────────────────────────────────────────────────────────

    /// Title, optional subtitle and trailing actions, then the page body, scrolling as one.
    pub fn page(&self, title: &str, subtitle: Option<&str>, actions: Vec<El>, body: El) -> El {
        let mut head = row().w_full().items_center().gap(12.0).child(
            col().grow(1.0).gap(4.0).child(self.h1(title.to_string())).children(
                subtitle.map(|s| self.muted(s.to_string())),
            ),
        );
        for a in actions {
            head = head.child(a);
        }
        col()
            .grow(1.0)
            .min_w(0.0)
            .h_full()
            .child(
                col()
                    .key("page-scroll")
                    .w_full()
                    .grow(1.0)
                    .min_h(0.0)
                    .scroll(rune::ScrollSpec::default())
                    .child(col().w_full().px(32.0).py(28.0).gap(24.0).child(head).child(body)),
            )
    }

    pub fn empty(&self, glyph: &'static Icon, message: &str) -> El {
        col()
            .w_full()
            .py(40.0)
            .gap(12.0)
            .center()
            .child(self.icon_tile(glyph, Tone::Neutral, 44.0))
            .child(self.muted(message.to_string()))
    }
}
