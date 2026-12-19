//! An ivory page, a warm sidebar and white surfaces with hairlines. Ink fills the primary
//! actions; rust marks where you are.

use iced::widget::{button, container, progress_bar, text_input};
use iced::{Border, Color, Font, Shadow, Theme, color, font, theme::Palette};

// iced's text engine asks for "Open Sans" and "Noto Sans Mono", which macOS
// does not ship; bold text then fell back to a monospace face. Name fonts
// every Mac has instead ("System Font", SF Pro, is a variable font whose
// bold the text engine does not pick). Other systems keep the generic
// families.
#[cfg(target_os = "macos")]
const SANS: font::Family = font::Family::Name("Helvetica Neue");
#[cfg(not(target_os = "macos"))]
const SANS: font::Family = font::Family::SansSerif;
#[cfg(target_os = "macos")]
const MONO_FAMILY: font::Family = font::Family::Name("Menlo");
#[cfg(not(target_os = "macos"))]
const MONO_FAMILY: font::Family = font::Family::Monospace;

pub const UI: Font = Font {
    family: SANS,
    ..Font::DEFAULT
};
pub const MONO: Font = Font {
    family: MONO_FAMILY,
    ..Font::DEFAULT
};
/// Page titles and the wordmark, as on rustyard.store.
pub const SERIF: Font = Font {
    family: SERIF_FAMILY,
    ..Font::DEFAULT
};
#[cfg(target_os = "macos")]
const SERIF_FAMILY: font::Family = font::Family::Name("Iowan Old Style");
#[cfg(target_os = "windows")]
const SERIF_FAMILY: font::Family = font::Family::Name("Georgia");
#[cfg(not(any(target_os = "macos", target_os = "windows")))]
const SERIF_FAMILY: font::Family = font::Family::Serif;
pub const BOLD: Font = Font {
    weight: font::Weight::Bold,
    ..UI
};
/// Helvetica Neue has no semibold face and would show bold, so macOS uses
/// its medium weight to keep the step between labels and headings.
pub const SEMIBOLD: Font = Font {
    weight: if cfg!(target_os = "macos") {
        font::Weight::Medium
    } else {
        font::Weight::Semibold
    },
    ..UI
};
pub const RADIUS: f32 = 8.0;
pub const CARD_RADIUS: f32 = 12.0;

/// Neutral colours the iced palette has no slot for.
pub struct Forge {
    /// The sidebar, and fills under the pointer.
    pub surface: Color,
    /// White surfaces on the page: fields, the current page, secondary buttons.
    pub paper: Color,
    /// The outline of a button or field.
    pub edge: Color,
    /// A surface under the pointer, and controls that sit on a surface.
    pub hover: Color,
    /// A control on a surface, under the pointer.
    pub raised: Color,
    pub line: Color,
    /// The accent as text and small marks; darker in light mode to stay
    /// readable on white.
    pub accent: Color,
    pub on_primary: Color,
}

pub fn forge(theme: &Theme) -> Forge {
    if theme.extended_palette().is_dark {
        Forge {
            surface: color!(0x201f1c),
            paper: color!(0x262522),
            edge: color!(0x3b3934),
            hover: color!(0x2c2b27),
            raised: color!(0x36342f),
            line: color!(0x302e2a),
            accent: color!(0xf0814a),
            on_primary: color!(0x191816),
        }
    } else {
        Forge {
            surface: color!(0xf3f0e7),
            paper: color!(0xffffff),
            edge: color!(0xdcd6c8),
            hover: color!(0xece8dd),
            raised: color!(0xe2ddd0),
            line: color!(0xe2ddd0),
            accent: color!(0xb83c0a),
            on_primary: color!(0xfaf9f5),
        }
    }
}

pub fn theme(dark: bool) -> Theme {
    if dark {
        Theme::custom(
            "Rustyard Dark",
            Palette {
                background: color!(0x191816),
                text: color!(0xf2efe8),
                primary: color!(0xfd5501),
                success: color!(0x6dbba6),
                warning: color!(0xd9a441),
                danger: color!(0xf07f6c),
            },
        )
    } else {
        Theme::custom(
            "Rustyard Light",
            Palette {
                background: color!(0xfaf9f5),
                text: color!(0x1f1e1d),
                primary: color!(0xfd5501),
                success: color!(0x1d7a5e),
                warning: color!(0x8f6212),
                danger: color!(0xb0412d),
            },
        )
    }
}

pub fn accent(theme: &Theme) -> Color {
    forge(theme).accent
}

pub fn muted(theme: &Theme) -> Color {
    // Dark text on white blends paler than white text on black.
    let dark = theme.extended_palette().is_dark;
    Color {
        a: if dark { 0.62 } else { 0.72 },
        ..theme.palette().text
    }
}

pub fn faint(theme: &Theme) -> Color {
    let dark = theme.extended_palette().is_dark;
    Color {
        a: if dark { 0.45 } else { 0.55 },
        ..theme.palette().text
    }
}

fn hovered(status: button::Status) -> bool {
    matches!(status, button::Status::Hovered | button::Status::Pressed)
}

/// The sidebar is a shade warmer than the page; a hairline separates them.
pub fn sidebar(theme: &Theme) -> container::Style {
    container::Style {
        background: Some(forge(theme).surface.into()),
        ..container::Style::default()
    }
}

pub fn divider(theme: &Theme) -> container::Style {
    container::Style {
        background: Some(forge(theme).line.into()),
        ..container::Style::default()
    }
}

/// A white block on the page with a hairline outline and no shadow.
pub fn card(theme: &Theme) -> container::Style {
    container::Style {
        background: Some(forge(theme).paper.into()),
        border: Border {
            color: forge(theme).line,
            width: 1.0,
            radius: CARD_RADIUS.into(),
        },
        ..container::Style::default()
    }
}

/// A short explanation beside the mouse.
pub fn hint(theme: &Theme) -> container::Style {
    let panel = panel(theme);
    container::Style {
        border: panel.border.rounded(8),
        shadow: Shadow {
            offset: iced::Vector::new(0.0, 4.0),
            blur_radius: 14.0,
            ..panel.shadow
        },
        ..panel
    }
}

pub fn panel(theme: &Theme) -> container::Style {
    container::Style {
        background: Some(forge(theme).paper.into()),
        border: Border {
            color: forge(theme).line,
            width: 1.0,
            radius: 12.0.into(),
        },
        shadow: Shadow {
            color: Color::from_rgba(0.0, 0.0, 0.0, 0.28),
            offset: iced::Vector::new(0.0, 12.0),
            blur_radius: 40.0,
        },
        ..container::Style::default()
    }
}

pub fn backdrop(_: &Theme) -> container::Style {
    container::Style {
        background: Some(Color::from_rgba(0.0, 0.0, 0.0, 0.5).into()),
        ..container::Style::default()
    }
}

pub fn code(theme: &Theme) -> container::Style {
    let f = forge(theme);
    container::Style {
        background: Some(f.paper.into()),
        border: Border {
            color: f.line,
            width: 1.0,
            radius: 10.0.into(),
        },
        ..container::Style::default()
    }
}

#[derive(Clone, Copy)]
pub enum Tone {
    Patina,
    Warn,
    Danger,
    Neutral,
    /// The orange of the Rust logo as text, for "Partly Rust".
    Rust,
}

fn tone_color(theme: &Theme, tone: Tone) -> Color {
    let p = theme.palette();
    match tone {
        Tone::Patina => p.success,
        Tone::Warn => p.warning,
        Tone::Danger => p.danger,
        Tone::Neutral => muted(theme),
        Tone::Rust => accent(theme),
    }
}

pub fn tone(theme: &Theme, tone: Tone) -> Color {
    tone_color(theme, tone)
}

pub fn relation(theme: &Theme, direct: bool) -> Color {
    if direct {
        theme.palette().success
    } else {
        theme.palette().warning
    }
}

/// The relation mark: a filled dot for direct, a ring for partial, so the
/// two differ in shape as well as colour.
pub fn relation_dot(direct: bool) -> impl Fn(&Theme) -> container::Style {
    move |theme| {
        let c = relation(theme, direct);
        container::Style {
            background: direct.then(|| c.into()),
            border: Border {
                color: c,
                width: if direct { 0.0 } else { 1.5 },
                radius: 1.5.into(),
            },
            ..container::Style::default()
        }
    }
}

pub fn tint(tone: Tone) -> impl Fn(&Theme) -> container::Style {
    move |theme| {
        let c = tone_color(theme, tone);
        container::Style {
            text_color: Some(c),
            background: Some(match tone {
                Tone::Neutral => forge(theme).surface.into(),
                _ => Color { a: 0.12, ..c }.into(),
            }),
            border: Border {
                radius: 6.0.into(),
                ..Border::default()
            },
            ..container::Style::default()
        }
    }
}

/// Outlined, not filled, so it stands out without reading as a button.
pub fn pill(tone: Tone) -> impl Fn(&Theme) -> container::Style {
    move |theme| {
        let c = tone_color(theme, tone);
        container::Style {
            text_color: Some(c),
            border: Border {
                color: c,
                width: 1.0,
                radius: 6.0.into(),
            },
            ..container::Style::default()
        }
    }
}

pub fn count(theme: &Theme) -> container::Style {
    container::Style {
        text_color: Some(Color::WHITE),
        background: Some(accent(theme).into()),
        border: Border {
            radius: 10.0.into(),
            ..Border::default()
        },
        ..container::Style::default()
    }
}

/// Monogram tiles are neutral, framed like a logo, so real logos and the
/// accent carry colour.
pub fn tile(theme: &Theme) -> container::Style {
    let f = forge(theme);
    container::Style {
        text_color: Some(muted(theme)),
        background: Some(f.paper.into()),
        border: Border {
            color: f.line,
            width: 1.0,
            radius: 10.0.into(),
        },
        ..container::Style::default()
    }
}

/// The white frame behind a logo, so dark and transparent logos keep their
/// edge on the ivory page.
pub fn logo_frame(radius: f32) -> impl Fn(&Theme) -> container::Style {
    move |theme| {
        let f = forge(theme);
        container::Style {
            background: Some(f.paper.into()),
            border: Border {
                color: f.line,
                width: 1.0,
                radius: radius.into(),
            },
            ..container::Style::default()
        }
    }
}

/// The page's main action: filled with the text colour, so ink on ivory
/// and ivory on the dark theme.
pub fn primary(theme: &Theme, status: button::Status) -> button::Style {
    let base = theme.palette().text;
    let bg = match status {
        button::Status::Hovered => Color { a: 0.86, ..base },
        button::Status::Pressed => Color { a: 0.78, ..base },
        button::Status::Disabled => Color { a: 0.3, ..base },
        button::Status::Active => base,
    };
    button::Style {
        background: Some(bg.into()),
        text_color: forge(theme).on_primary,
        border: Border {
            radius: RADIUS.into(),
            ..Border::default()
        },
        ..button::Style::default()
    }
}

/// Every action that is not the page's main one: white with an outline.
pub fn secondary(theme: &Theme, status: button::Status) -> button::Style {
    let f = forge(theme);
    let disabled = status == button::Status::Disabled;
    button::Style {
        background: Some(if hovered(status) { f.surface } else { f.paper }.into()),
        text_color: if disabled { faint(theme) } else { theme.palette().text },
        border: Border {
            color: f.edge,
            width: 1.0,
            radius: RADIUS.into(),
        },
        ..button::Style::default()
    }
}

pub fn danger(theme: &Theme, status: button::Status) -> button::Style {
    let c = theme.palette().danger;
    button::Style {
        background: hovered(status).then(|| Color { a: 0.12, ..c }.into()),
        text_color: c,
        border: Border {
            radius: RADIUS.into(),
            ..Border::default()
        },
        ..button::Style::default()
    }
}

pub fn link(theme: &Theme, status: button::Status) -> button::Style {
    button::Style {
        background: None,
        text_color: if status == button::Status::Hovered {
            theme.palette().text
        } else {
            accent(theme)
        },
        ..button::Style::default()
    }
}

pub fn row(theme: &Theme, status: button::Status) -> button::Style {
    button::Style {
        background: hovered(status).then(|| forge(theme).surface.into()),
        text_color: theme.palette().text,
        border: Border {
            radius: CARD_RADIUS.into(),
            ..Border::default()
        },
        ..button::Style::default()
    }
}

/// A row that can be picked: it fills under the pointer. The checkbox
/// alone shows whether it is picked.
pub fn pick_row(theme: &Theme, status: button::Status) -> button::Style {
    button::Style {
        background: hovered(status).then(|| forge(theme).surface.into()),
        text_color: theme.palette().text,
        border: Border {
            radius: RADIUS.into(),
            ..Border::default()
        },
        ..button::Style::default()
    }
}

pub fn quiet(theme: &Theme, status: button::Status) -> button::Style {
    button::Style {
        background: hovered(status).then(|| forge(theme).raised.into()),
        text_color: if hovered(status) {
            theme.palette().text
        } else {
            muted(theme)
        },
        border: Border {
            radius: 6.0.into(),
            ..Border::default()
        },
        ..button::Style::default()
    }
}

/// The "Oxidize your app" card at the foot of the sidebar.
pub fn promo(active: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |theme, status| {
        let f = forge(theme);
        button::Style {
            background: Some(
                if active || hovered(status) {
                    f.paper
                } else {
                    theme.palette().background
                }
                .into(),
            ),
            text_color: theme.palette().text,
            border: Border {
                color: f.line,
                width: 1.0,
                radius: 11.0.into(),
            },
            ..button::Style::default()
        }
    }
}

/// A floating bar pinned to the bottom of the page.
pub fn bar(theme: &Theme) -> container::Style {
    let f = forge(theme);
    container::Style {
        background: Some(f.paper.into()),
        border: Border {
            color: f.line,
            width: 1.0,
            radius: 10.0.into(),
        },
        shadow: Shadow {
            color: Color::from_rgba(0.0, 0.0, 0.0, 0.25),
            offset: iced::Vector::new(0.0, 8.0),
            blur_radius: 28.0,
        },
        ..container::Style::default()
    }
}

/// A progress bar: an orange fill on a quiet track.
pub fn gauge(theme: &Theme) -> progress_bar::Style {
    progress_bar::Style {
        background: forge(theme).raised.into(),
        bar: theme.palette().primary.into(),
        border: Border {
            radius: 3.0.into(),
            ..Border::default()
        },
    }
}

/// The groove a progress bar fills.
pub fn track(theme: &Theme) -> container::Style {
    container::Style {
        background: Some(forge(theme).raised.into()),
        border: Border {
            radius: 3.0.into(),
            ..Border::default()
        },
        ..container::Style::default()
    }
}

/// What fills a progress bar.
pub fn meter(theme: &Theme) -> container::Style {
    container::Style {
        background: Some(theme.palette().primary.into()),
        border: Border {
            radius: 3.0.into(),
            ..Border::default()
        },
        ..container::Style::default()
    }
}

/// The track of a segmented control.
pub fn segments(theme: &Theme) -> container::Style {
    container::Style {
        background: Some(forge(theme).hover.into()),
        border: Border {
            radius: 10.0.into(),
            ..Border::default()
        },
        ..container::Style::default()
    }
}

/// One option of a segmented control; the chosen one is raised.
pub fn segment(active: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |theme, status| {
        let f = forge(theme);
        button::Style {
            background: if active {
                Some(f.paper.into())
            } else if hovered(status) {
                Some(f.raised.into())
            } else {
                None
            },
            text_color: if active { theme.palette().text } else { muted(theme) },
            border: Border {
                radius: 8.0.into(),
                ..Border::default()
            },
            shadow: if active {
                Shadow {
                    color: Color::from_rgba(0.0, 0.0, 0.0, 0.12),
                    offset: iced::Vector::new(0.0, 1.0),
                    blur_radius: 2.0,
                }
            } else {
                Shadow::default()
            },
            ..button::Style::default()
        }
    }
}

/// A page in the sidebar; the current one is a white pill.
pub fn nav(active: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |theme, status| {
        let f = forge(theme);
        button::Style {
            background: if active {
                Some(f.paper.into())
            } else if hovered(status) {
                Some(f.hover.into())
            } else {
                None
            },
            text_color: if active { theme.palette().text } else { muted(theme) },
            border: Border {
                color: if active { f.line } else { Color::TRANSPARENT },
                width: 1.0,
                radius: 9.0.into(),
            },
            shadow: if active {
                Shadow {
                    color: Color::from_rgba(0.24, 0.16, 0.08, 0.08),
                    offset: iced::Vector::new(0.0, 1.0),
                    blur_radius: 2.0,
                }
            } else {
                Shadow::default()
            },
            ..button::Style::default()
        }
    }
}

pub fn search(theme: &Theme, status: text_input::Status) -> text_input::Style {
    let f = forge(theme);
    let p = theme.palette();
    let focused = matches!(status, text_input::Status::Focused { .. });
    let hover = matches!(status, text_input::Status::Hovered);
    text_input::Style {
        background: f.paper.into(),
        border: Border {
            color: if focused {
                Color { a: 0.55, ..p.text }
            } else if hover {
                f.edge
            } else {
                f.line
            },
            width: 1.0,
            radius: 13.0.into(),
        },
        icon: muted(theme),
        placeholder: faint(theme),
        value: p.text,
        selection: Color { a: 0.3, ..p.primary },
    }
}
