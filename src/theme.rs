//! Colors, fonts and vector icons.

use egui::{self, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, Painter, Rect, Shape, Stroke, StrokeKind, Vec2, pos2, vec2};
use serde::{Deserialize, Serialize};

/// Mochi: fifteen themes that look different at a glance, the ones Lyrivo has (Maia's 122
/// were mostly each other's twins: 103 had one closer than the eye tells). The accent is
/// chosen by itself, in any of them. The names that went are read as the one most like it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum ThemeName {
    #[default]
    #[serde(alias = "Navy", alias = "TokyoNight", alias = "RosePine", alias = "CatppuccinMacchiato", alias = "RosePineMoon", alias = "TokyoNightStorm", alias = "Nightfox", alias = "GitHubDimmed", alias = "Horizon", alias = "Synthwave", alias = "Moonlight", alias = "Poimandres", alias = "Iceberg", alias = "Andromeda", alias = "Duskfox", alias = "Embark", alias = "TokyoNightMoon", alias = "ChallengerDeep", alias = "CatppuccinFrappe")]
    Mocha,
    #[serde(alias = "Midnight", alias = "Lagoon", alias = "AyuDark", alias = "KanagawaDragon", alias = "FlexokiDark", alias = "GitHubDark", alias = "Oxocarbon", alias = "Vesper", alias = "VitesseDark", alias = "Everblush", alias = "Jellybeans", alias = "Srcery", alias = "Cyberdream", alias = "Vague", alias = "Moonfly", alias = "MaterialOcean", alias = "Oldworld", alias = "AuraDark", alias = "Houston", alias = "Lackluster", alias = "FleetDark")]
    Carbonfox,
    #[serde(alias = "Darcula")]
    Zenburn,
    #[serde(alias = "Dracula", alias = "OneDark", alias = "Everforest", alias = "Palenight", alias = "AyuMirage", alias = "DoomOne", alias = "Sonokai", alias = "EdgeDark", alias = "Mariana", alias = "Nordfox")]
    Nord,
    #[serde(alias = "OceanicNext", alias = "SelenizedDark")]
    Cobalt2,
    NightOwl,
    ShadesOfPurple,
    #[serde(alias = "Noctis")]
    SolarizedDark,
    #[serde(alias = "Graphite", alias = "Kanagawa", alias = "Monokai", alias = "TomorrowNight", alias = "DarkModern", alias = "XcodeDark", alias = "MaterialDarker", alias = "GruvboxMaterial", alias = "MonokaiPro", alias = "Terafox", alias = "Eighties", alias = "Panda", alias = "SpacemacsDark", alias = "MelangeDark")]
    Gruvbox,
    #[serde(alias = "ModusVivendi")]
    HighContrastDark,
    #[serde(alias = "RosePineDawn", alias = "AyuLight", alias = "TokyoNightDay", alias = "LightOwl", alias = "Dayfox", alias = "IcebergLight", alias = "QuietLight", alias = "PaperColor", alias = "Dawnfox", alias = "EdgeLight", alias = "Zenbones", alias = "SpacemacsLight", alias = "MelangeLight", alias = "MaterialLighter", alias = "PencilLight")]
    Latte,
    #[serde(alias = "Light", alias = "Linen", alias = "OneLight", alias = "FlexokiLight", alias = "GitHubLight", alias = "Tomorrow", alias = "ModusOperandi", alias = "LightModern", alias = "IntelliJLight", alias = "XcodeLight", alias = "VitesseLight", alias = "Alabaster", alias = "Leuven", alias = "DoomOneLight", alias = "BlulocoLight", alias = "MinLight", alias = "HighContrastLight")]
    Paper,
    #[serde(alias = "EverforestLight", alias = "SelenizedLight", alias = "Alucard", alias = "NoctisLux")]
    SolarizedLight,
    #[serde(alias = "KanagawaLotus", alias = "GruvboxMaterialLight")]
    GruvboxLight,
    #[serde(alias = "MonokaiProLight")]
    HorizonLight,
}

impl ThemeName {
    pub const ALL: [ThemeName; 15] = [
        ThemeName::Mocha,
        ThemeName::Carbonfox,
        ThemeName::Zenburn,
        ThemeName::Nord,
        ThemeName::Cobalt2,
        ThemeName::NightOwl,
        ThemeName::ShadesOfPurple,
        ThemeName::SolarizedDark,
        ThemeName::Gruvbox,
        ThemeName::HighContrastDark,
        ThemeName::Latte,
        ThemeName::Paper,
        ThemeName::SolarizedLight,
        ThemeName::GruvboxLight,
        ThemeName::HorizonLight,
    ];
    pub fn label(self) -> &'static str {
        match self {
            ThemeName::Paper => "Paper",
            ThemeName::Mocha => "Catppuccin Mocha",
            ThemeName::Gruvbox => "Gruvbox",
            ThemeName::Latte => "Catppuccin Latte",
            ThemeName::Nord => "Nord",
            ThemeName::SolarizedLight => "Solarized Light",
            ThemeName::GruvboxLight => "Gruvbox Light",
            ThemeName::SolarizedDark => "Solarized Dark",
            ThemeName::NightOwl => "Night Owl",
            ThemeName::Zenburn => "Zenburn",
            ThemeName::Cobalt2 => "Cobalt2",
            ThemeName::ShadesOfPurple => "Shades of Purple",
            ThemeName::Carbonfox => "Carbonfox",
            ThemeName::HorizonLight => "Horizon Light",
            ThemeName::HighContrastDark => "High Contrast Dark",
        }
    }
    /// A line about the theme, under its name in the theme picker.
    pub fn blurb(self) -> &'static str {
        match self {
            ThemeName::Paper => "Clean white",
            ThemeName::Mocha => "Pastels on dark",
            ThemeName::Gruvbox => "Warm and retro",
            ThemeName::Latte => "Pastels on light",
            ThemeName::Nord => "Arctic blue-grey",
            ThemeName::SolarizedLight => "Warm and low-glare",
            ThemeName::GruvboxLight => "Warm and retro, by day",
            ThemeName::SolarizedDark => "Calm teal depths",
            ThemeName::NightOwl => "Deep blue for late hours",
            ThemeName::Zenburn => "Low contrast, easy on the eyes",
            ThemeName::Cobalt2 => "Bold blue and gold",
            ThemeName::ShadesOfPurple => "Purple and gold",
            ThemeName::Carbonfox => "Nightfox on carbon black",
            ThemeName::HorizonLight => "Sunrise pink",
            ThemeName::HighContrastDark => "White on black, yellow selection",
        }
    }
    pub fn is_light(self) -> bool {
        matches!(self, ThemeName::Latte | ThemeName::Paper | ThemeName::SolarizedLight | ThemeName::GruvboxLight | ThemeName::HorizonLight)
    }
}

/// Colours for highlighted code: keywords, types, strings, comments, numbers.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Syntax {
    pub keyword: Color32,
    pub kind: Color32,
    pub string: Color32,
    pub comment: Color32,
    /// Numbers, and the constants and escapes that most themes colour alike.
    pub number: Color32,
    /// Function and method names, called or defined.
    pub function: Color32,
    /// Fields, object keys, markup attributes and shell variables.
    pub property: Color32,
    /// Attributes, macros, decorators and lifetimes: what is about the code.
    pub meta: Color32,
}

impl Syntax {
    /// The same colours whatever the theme (only light and dark differ).
    pub fn classic(dark: bool) -> Syntax {
        let c = Color32::from_rgb;
        if dark {
            Syntax { keyword: c(0xc6, 0x92, 0xf2), kind: c(0x5e, 0xc4, 0xd8), string: c(0x9c, 0xcf, 0x7a), comment: c(0x7b, 0x7e, 0x85), number: c(0xf0, 0xa0, 0x6a), function: c(0x6c, 0xb0, 0xf4), property: c(0xe8, 0x8b, 0x8b), meta: c(0xe3, 0xc9, 0x7a) }
        } else {
            Syntax { keyword: c(0x7a, 0x2e, 0xb8), kind: c(0x0b, 0x6e, 0x8a), string: c(0x3a, 0x7d, 0x1e), comment: c(0x7d, 0x83, 0x8c), number: c(0xb0, 0x52, 0x10), function: c(0x1f, 0x5f, 0xbf), property: c(0xb3, 0x26, 0x1e), meta: c(0x8a, 0x6a, 0x00) }
        }
    }

    /// The theme's own: built from its accent and colours, so code fits the window.
    pub fn of(t: ThemeName) -> Syntax {
        let c = Color32::from_rgb;
        let (keyword, kind, string, comment, number, function, property, meta) = match t {
            ThemeName::Paper => (c(0x1f, 0x5f, 0xd6), c(0x0e, 0x7c, 0x86), c(0x2f, 0x7d, 0x32), c(0x86, 0x8d, 0x98), c(0xb4, 0x53, 0x09), c(0x6f, 0x42, 0xc1), c(0xb4, 0x23, 0x18), c(0x8a, 0x5a, 0x00)),
            ThemeName::Mocha => (c(0xcb, 0xa6, 0xf7), c(0xf9, 0xe2, 0xaf), c(0xa6, 0xe3, 0xa1), c(0x7f, 0x84, 0x9c), c(0xfa, 0xb3, 0x87), c(0x89, 0xb4, 0xfa), c(0xb4, 0xbe, 0xfe), c(0x94, 0xe2, 0xd5)),
            ThemeName::Gruvbox => (c(0xfb, 0x49, 0x34), c(0xfa, 0xbd, 0x2f), c(0xb8, 0xbb, 0x26), c(0x92, 0x83, 0x74), c(0xd3, 0x86, 0x9b), c(0x8e, 0xc0, 0x7c), c(0x83, 0xa5, 0x98), c(0xfe, 0x80, 0x19)),
            // Its yellow, green and peach a shade deeper, to read on its light base.
            ThemeName::Latte => (c(0x88, 0x39, 0xef), c(0xb6, 0x74, 0x17), c(0x3c, 0x96, 0x28), c(0x8c, 0x8f, 0xa1), c(0xdf, 0x57, 0x09), c(0x1e, 0x66, 0xf5), c(0x58, 0x68, 0xdc), c(0x17, 0x92, 0x99)),
            ThemeName::Nord => (c(0x81, 0xa1, 0xc1), c(0x8f, 0xbc, 0xbb), c(0xa3, 0xbe, 0x8c), c(0x61, 0x6e, 0x88), c(0xb4, 0x8e, 0xad), c(0x88, 0xc0, 0xd0), c(0xeb, 0xcb, 0x8b), c(0xd0, 0x87, 0x70)),
            // The light ones' greens, yellows and cyans a shade deeper, to read on their base.
            ThemeName::SolarizedLight => (c(0x7d, 0x8f, 0x00), c(0xaa, 0x80, 0x00), c(0x26, 0x94, 0x8b), c(0x93, 0xa1, 0xa1), c(0xd3, 0x36, 0x82), c(0x26, 0x8b, 0xd2), c(0x6c, 0x71, 0xc4), c(0xcb, 0x4b, 0x16)),
            ThemeName::GruvboxLight => (c(0x9d, 0x00, 0x06), c(0xb5, 0x76, 0x14), c(0x79, 0x74, 0x0e), c(0x92, 0x83, 0x74), c(0x8f, 0x3f, 0x71), c(0x42, 0x7b, 0x58), c(0x07, 0x66, 0x78), c(0xaf, 0x3a, 0x03)),
            ThemeName::SolarizedDark => (c(0x85, 0x99, 0x00), c(0xb5, 0x89, 0x00), c(0x2a, 0xa1, 0x98), c(0x58, 0x6e, 0x75), c(0xd3, 0x36, 0x82), c(0x26, 0x8b, 0xd2), c(0x6c, 0x71, 0xc4), c(0xcb, 0x4b, 0x16)),
            ThemeName::NightOwl => (c(0xc7, 0x92, 0xea), c(0xff, 0xcb, 0x8b), c(0xec, 0xc4, 0x8d), c(0x63, 0x77, 0x77), c(0xf7, 0x8c, 0x6c), c(0x82, 0xaa, 0xff), c(0x7f, 0xdb, 0xca), c(0xad, 0xdb, 0x67)),
            ThemeName::Zenburn => (c(0xf0, 0xdf, 0xaf), c(0x7c, 0xb8, 0xbb), c(0xcc, 0x93, 0x93), c(0x7f, 0x9f, 0x7f), c(0x8c, 0xd0, 0xd3), c(0xef, 0xef, 0x8f), c(0xdf, 0xaf, 0x8f), c(0xdc, 0x8c, 0xc3)),
            ThemeName::Cobalt2 => (c(0xff, 0x9d, 0x00), c(0x80, 0xff, 0xbb), c(0xa5, 0xff, 0x90), c(0x00, 0x88, 0xff), c(0xff, 0x62, 0x8c), c(0xff, 0xc6, 0x00), c(0x9e, 0xff, 0xff), c(0xfb, 0x94, 0xff)),
            ThemeName::ShadesOfPurple => (c(0xff, 0x9d, 0x00), c(0xfb, 0x94, 0xff), c(0xa5, 0xff, 0x90), c(0xb3, 0x62, 0xff), c(0xff, 0x62, 0x8c), c(0xfa, 0xd0, 0x00), c(0x9e, 0xff, 0xff), c(0x80, 0xff, 0xbb)),
            ThemeName::Carbonfox => (c(0xbe, 0x95, 0xff), c(0x08, 0xbd, 0xba), c(0x25, 0xbe, 0x6a), c(0x6e, 0x6f, 0x70), c(0x3d, 0xdb, 0xd9), c(0x78, 0xa9, 0xff), c(0x33, 0xb1, 0xff), c(0xee, 0x53, 0x96)),
            ThemeName::HorizonLight => (c(0x8a, 0x31, 0xb9), c(0xc7, 0x4d, 0x0c), c(0x1d, 0x89, 0x91), c(0x96, 0x8a, 0x87), c(0xdc, 0x33, 0x18), c(0xe9, 0x53, 0x78), c(0xda, 0x10, 0x3f), c(0x2e, 0x8b, 0x57)),
            // Every colour at 7:1 or more against the background, comments included.
            ThemeName::HighContrastDark => (c(0xd9, 0xa6, 0xff), c(0x5e, 0xe7, 0xff), c(0xa6, 0xf2, 0x8c), c(0xc8, 0xc8, 0xc8), c(0xff, 0xb8, 0x6b), c(0x8c, 0xbc, 0xff), c(0xff, 0xa8, 0xa8), c(0xff, 0xe0, 0x7a)),
        };
        Syntax { keyword, kind, string, comment, number, function, property, meta }
    }
}

#[derive(Clone, Copy)]
pub struct Palette {
    pub dark: bool,
    pub bg: Color32,
    pub panel: Color32,
    pub sidebar: Color32,
    pub raised: Color32,
    pub hover: Color32,
    pub selected: Color32,
    pub cursor: Color32,
    pub accent: Color32,
    pub text: Color32,
    pub text_dim: Color32,
    pub border: Color32,
    pub danger: Color32,
    /// Title strip behind the tabs (the active tab takes the content color).
    pub chrome: Color32,
    /// Alternate (striped) rows.
    pub alt: Color32,
    /// Hovered list rows: a tint of the selection color.
    pub row_hover: Color32,
    /// Highlighted code (the theme's own, or the classic set: `Syntax`).
    pub syntax: Syntax,
    /// Something to mind but not wrong: a drive nearly full, a changed file.
    pub warn: Color32,
    /// A high-contrast theme: the keyboard's cursor gets a thicker ring.
    pub strong: bool,
}

impl Palette {
    /// Text on the accent (a dialog's main button): white on a deep accent, near black on
    /// a light one, whichever reads better (the two meet at a luminance of 0.19).
    pub fn on_accent(&self) -> Color32 {
        let lin = |c: u8| {
            let c = c as f32 / 255.0;
            if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
        };
        let a = self.accent;
        let lum = 0.2126 * lin(a.r()) + 0.7152 * lin(a.g()) + 0.0722 * lin(a.b());
        if lum < 0.19 { Color32::WHITE } else { Color32::from_gray(24) }
    }

    /// Text on a selected row: white on a deep selection colour, the theme's own text on
    /// a pale one (white there all but disappears).
    pub fn on_sel(&self) -> Color32 {
        let lin = |c: u8| {
            let c = c as f32 / 255.0;
            if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
        };
        let s = self.selected;
        let lum = 0.2126 * lin(s.r()) + 0.7152 * lin(s.g()) + 0.0722 * lin(s.b());
        // A high-contrast selection is bright on a dark theme: black on it, not the
        // theme's white text.
        if lum < 0.3 { Color32::WHITE } else if self.strong && self.dark { Color32::BLACK } else { self.text }
    }

    /// A quiet card inside a popup (a group of rows): a step from the popup towards the
    /// window, as Options draws its groups.
    pub fn card(&self) -> Color32 {
        self.raised.lerp_to_gamma(self.bg, 0.45)
    }

    pub fn card_line(&self) -> Color32 {
        self.border.gamma_multiply(0.8)
    }

    /// Secondary text on a selected row: the text a little blended into the selection. The
    /// dim grey used elsewhere sinks into it. Mochi: only as far as it reads (4.5 to 1), on
    /// the keyboard's own row too, which has the most colour.
    pub fn on_sel_dim(&self) -> Color32 {
        if self.strong {
            return self.on_sel().lerp_to_gamma(self.selected, 0.3);
        }
        let quiet = |k: i32| crate::mochi::mix(self.text, self.selected, k as f32 * 0.05);
        (1..=6).rev().map(quiet).find(|c| [self.selected, self.cursor].iter().all(|b| crate::mochi::contrast(*c, *b) >= 4.5)).unwrap_or(self.text)
    }
}

pub fn palette(t: ThemeName) -> Palette {
    palette_in(t, crate::mochi::accent_index())
}

/// Mochi: the theme with the accent `accent` (`mochi::OWN`: its own).
pub fn palette_in(t: ThemeName, accent: usize) -> Palette {
    let mut p = base_palette(t);
    let mix = |a: Color32, b: Color32, t: f32| Color32::from_rgb((a.r() as f32 + (b.r() as f32 - a.r() as f32) * t) as u8, (a.g() as f32 + (b.g() as f32 - a.g() as f32) * t) as u8, (a.b() as f32 + (b.b() as f32 - a.b() as f32) * t) as u8);
    p.chrome = mix(p.sidebar, p.text, if p.dark { 0.07 } else { 0.05 });
    p.alt = mix(p.panel, p.text, if p.dark { 0.035 } else { 0.03 });
    p.row_hover = mix(p.panel, p.selected, if p.dark { 0.35 } else { 0.22 });
    p.warn = crate::gitstatus::AMBER;
    // High contrast sets every field itself: nothing mixed, nothing faint.
    if t == ThemeName::HighContrastDark {
        p.chrome = Color32::from_rgb(0x0a, 0x0a, 0x0a);
        p.alt = Color32::from_rgb(0x12, 0x12, 0x12);
        p.row_hover = Color32::from_rgb(0x2e, 0x2e, 0x2e);
        p.warn = Color32::from_rgb(0xff, 0xc2, 0x3d);
    }
    p.syntax = Syntax::of(t);
    crate::mochi::restyle(t, accent, &mut p);
    p
}

fn base_palette(t: ThemeName) -> Palette {
    let c = Color32::from_rgb;
    let z = Color32::TRANSPARENT;
    match t {
        ThemeName::Paper => Palette {
            dark: false,
            bg: c(0xf7, 0xf8, 0xfa),
            panel: c(0xff, 0xff, 0xff),
            sidebar: c(0xee, 0xf0, 0xf3),
            raised: c(0xe8, 0xeb, 0xef),
            hover: c(0xe9, 0xee, 0xf6),
            selected: c(0xd4, 0xe4, 0xfb),
            cursor: c(0xbf, 0xd6, 0xf8),
            accent: c(0x1f, 0x6f, 0xeb),
            text: c(0x1c, 0x1f, 0x24),
            text_dim: c(0x6a, 0x72, 0x7f),
            border: c(0xdc, 0xe0, 0xe6),
            danger: c(0xd6, 0x33, 0x33),
            chrome: z,
            alt: z,
            row_hover: z,
            syntax: Syntax::classic(true),
            warn: z,
            strong: false,
        },
        ThemeName::Mocha => Palette {
            dark: true,
            bg: c(0x18, 0x18, 0x25),
            panel: c(0x1e, 0x1e, 0x2e),
            sidebar: c(0x18, 0x18, 0x25),
            raised: c(0x26, 0x26, 0x38),
            hover: c(0x31, 0x32, 0x44),
            selected: c(0x3e, 0x3a, 0x5e),
            cursor: c(0x4d, 0x47, 0x75),
            accent: c(0xcb, 0xa6, 0xf7),
            text: c(0xcd, 0xd6, 0xf4),
            text_dim: c(0x93, 0x99, 0xb2),
            border: c(0x31, 0x32, 0x44),
            danger: c(0xf3, 0x8b, 0xa8),
            chrome: z,
            alt: z,
            row_hover: z,
            syntax: Syntax::classic(true),
            warn: z,
            strong: false,
        },
        ThemeName::Gruvbox => Palette {
            dark: true,
            bg: c(0x1d, 0x20, 0x21),
            panel: c(0x28, 0x28, 0x28),
            sidebar: c(0x1d, 0x20, 0x21),
            raised: c(0x32, 0x30, 0x2f),
            hover: c(0x3c, 0x38, 0x36),
            selected: c(0x50, 0x49, 0x45),
            cursor: c(0x66, 0x5c, 0x54),
            accent: c(0xd7, 0x99, 0x21),
            text: c(0xeb, 0xdb, 0xb2),
            text_dim: c(0xa8, 0x99, 0x84),
            border: c(0x3c, 0x38, 0x36),
            danger: c(0xfb, 0x49, 0x34),
            chrome: z,
            alt: z,
            row_hover: z,
            syntax: Syntax::classic(true),
            warn: z,
            strong: false,
        },
        ThemeName::Latte => Palette {
            dark: false,
            bg: c(0xe6, 0xe9, 0xef),
            panel: c(0xef, 0xf1, 0xf5),
            sidebar: c(0xe6, 0xe9, 0xef),
            raised: c(0xdc, 0xe0, 0xe8),
            hover: c(0xe1, 0xe4, 0xed),
            selected: c(0xdd, 0xd3, 0xf6),
            cursor: c(0xcc, 0xbd, 0xf2),
            accent: c(0x88, 0x39, 0xef),
            text: c(0x4c, 0x4f, 0x69),
            text_dim: c(0x6c, 0x6f, 0x85),
            border: c(0xcc, 0xd0, 0xda),
            danger: c(0xd2, 0x0f, 0x39),
            chrome: z,
            alt: z,
            row_hover: z,
            syntax: Syntax::classic(false),
            warn: z,
            strong: false,
        },
        ThemeName::Nord => Palette {
            dark: true,
            bg: c(0x27, 0x2c, 0x36),
            panel: c(0x2e, 0x34, 0x40),
            sidebar: c(0x29, 0x2e, 0x39),
            raised: c(0x3b, 0x42, 0x52),
            hover: c(0x3b, 0x42, 0x52),
            selected: c(0x43, 0x4c, 0x5e),
            cursor: c(0x4c, 0x56, 0x6a),
            accent: c(0x88, 0xc0, 0xd0),
            text: c(0xec, 0xef, 0xf4),
            text_dim: c(0x9a, 0xa3, 0xb5),
            border: c(0x3b, 0x42, 0x52),
            danger: c(0xbf, 0x61, 0x6a),
            chrome: z,
            alt: z,
            row_hover: z,
            syntax: Syntax::classic(true),
            warn: z,
            strong: false,
        },
        ThemeName::SolarizedLight => Palette {
            dark: false,
            bg: c(0xee, 0xe8, 0xd5),
            panel: c(0xfd, 0xf6, 0xe3),
            sidebar: c(0xee, 0xe8, 0xd5),
            raised: c(0xe9, 0xe2, 0xcb),
            hover: c(0xf3, 0xec, 0xd8),
            selected: c(0xd8, 0xe6, 0xe8),
            cursor: c(0xc6, 0xda, 0xdf),
            accent: c(0x26, 0x8b, 0xd2),
            text: c(0x07, 0x36, 0x42),
            text_dim: c(0x65, 0x7b, 0x83),
            border: c(0xdd, 0xd6, 0xc1),
            danger: c(0xdc, 0x32, 0x2f),
            chrome: z,
            alt: z,
            row_hover: z,
            syntax: Syntax::classic(false),
            warn: z,
            strong: false,
        },
        ThemeName::GruvboxLight => Palette {
            dark: false,
            bg: c(0xf2, 0xe5, 0xbc),
            panel: c(0xfb, 0xf1, 0xc7),
            sidebar: c(0xf2, 0xe5, 0xbc),
            raised: c(0xeb, 0xdb, 0xb2),
            hover: c(0xf2, 0xe5, 0xbc),
            selected: c(0xe5, 0xd5, 0xab),
            cursor: c(0xd5, 0xc4, 0xa1),
            accent: c(0x07, 0x66, 0x78),
            text: c(0x3c, 0x38, 0x36),
            text_dim: c(0x7c, 0x6f, 0x64),
            border: c(0xe0, 0xd0, 0xa8),
            danger: c(0x9d, 0x00, 0x06),
            chrome: z,
            alt: z,
            row_hover: z,
            syntax: Syntax::classic(false),
            warn: z,
            strong: false,
        },
        ThemeName::SolarizedDark => Palette {
            dark: true,
            bg: c(0x00, 0x22, 0x2b),
            panel: c(0x00, 0x2b, 0x36),
            sidebar: c(0x00, 0x25, 0x2f),
            raised: c(0x07, 0x36, 0x42),
            hover: c(0x08, 0x3a, 0x47),
            selected: c(0x11, 0x47, 0x56),
            cursor: c(0x1a, 0x5a, 0x6b),
            accent: c(0x26, 0x8b, 0xd2),
            text: c(0xaa, 0xb5, 0xb5),
            text_dim: c(0x65, 0x7b, 0x83),
            border: c(0x07, 0x36, 0x42),
            danger: c(0xdc, 0x32, 0x2f),
            chrome: z,
            alt: z,
            row_hover: z,
            syntax: Syntax::classic(true),
            warn: z,
            strong: false,
        },
        ThemeName::NightOwl => Palette {
            dark: true,
            bg: c(0x01, 0x0e, 0x1a),
            panel: c(0x01, 0x16, 0x27),
            sidebar: c(0x01, 0x11, 0x1d),
            raised: c(0x0b, 0x29, 0x42),
            hover: c(0x0e, 0x2a, 0x40),
            selected: c(0x1d, 0x3b, 0x53),
            cursor: c(0x23, 0x4d, 0x70),
            accent: c(0x82, 0xaa, 0xff),
            text: c(0xd6, 0xde, 0xeb),
            text_dim: c(0x7f, 0x97, 0xab),
            border: c(0x0b, 0x29, 0x42),
            danger: c(0xef, 0x53, 0x50),
            chrome: z,
            alt: z,
            row_hover: z,
            syntax: Syntax::classic(true),
            warn: z,
            strong: false,
        },
        ThemeName::Zenburn => Palette {
            dark: true,
            bg: c(0x38, 0x38, 0x38),
            panel: c(0x3f, 0x3f, 0x3f),
            sidebar: c(0x38, 0x38, 0x38),
            raised: c(0x4f, 0x4f, 0x4f),
            hover: c(0x4a, 0x4a, 0x4a),
            selected: c(0x5b, 0x62, 0x5e),
            cursor: c(0x6f, 0x7f, 0x78),
            accent: c(0x8c, 0xd0, 0xd3),
            text: c(0xdc, 0xdc, 0xcc),
            text_dim: c(0x9f, 0xaf, 0xaf),
            border: c(0x4f, 0x4f, 0x4f),
            danger: c(0xcc, 0x93, 0x93),
            chrome: z,
            alt: z,
            row_hover: z,
            syntax: Syntax::classic(true),
            warn: z,
            strong: false,
        },
        ThemeName::Cobalt2 => Palette {
            dark: true,
            bg: c(0x15, 0x23, 0x2d),
            panel: c(0x19, 0x35, 0x49),
            sidebar: c(0x15, 0x23, 0x2d),
            raised: c(0x1f, 0x46, 0x62),
            hover: c(0x1e, 0x40, 0x58),
            selected: c(0x00, 0x50, 0xa4),
            cursor: c(0x0d, 0x6a, 0xd1),
            accent: c(0xff, 0xc6, 0x00),
            text: c(0xff, 0xff, 0xff),
            text_dim: c(0x9f, 0xb3, 0xc8),
            border: c(0x0d, 0x3a, 0x58),
            danger: c(0xff, 0x62, 0x8c),
            chrome: z,
            alt: z,
            row_hover: z,
            syntax: Syntax::classic(true),
            warn: z,
            strong: false,
        },
        ThemeName::ShadesOfPurple => Palette {
            dark: true,
            bg: c(0x1e, 0x1e, 0x3f),
            panel: c(0x2d, 0x2b, 0x55),
            sidebar: c(0x22, 0x22, 0x44),
            raised: c(0x1e, 0x1e, 0x3f),
            hover: c(0x37, 0x35, 0x6b),
            selected: c(0x4d, 0x4a, 0x8c),
            cursor: c(0x74, 0x48, 0xb0),
            accent: c(0xfa, 0xd0, 0x00),
            text: c(0xff, 0xff, 0xff),
            text_dim: c(0xa5, 0x99, 0xe9),
            border: c(0x25, 0x25, 0x4b),
            danger: c(0xec, 0x3a, 0x37),
            chrome: z,
            alt: z,
            row_hover: z,
            syntax: Syntax::classic(true),
            warn: z,
            strong: false,
        },
        ThemeName::Carbonfox => Palette {
            dark: true,
            bg: c(0x0c, 0x0c, 0x0c),
            panel: c(0x16, 0x16, 0x16),
            sidebar: c(0x0c, 0x0c, 0x0c),
            raised: c(0x25, 0x25, 0x25),
            hover: c(0x25, 0x25, 0x25),
            selected: c(0x2a, 0x2a, 0x2a),
            cursor: c(0x52, 0x52, 0x53),
            accent: c(0x78, 0xa9, 0xff),
            text: c(0xf2, 0xf4, 0xf8),
            text_dim: c(0x7b, 0x7c, 0x7e),
            border: c(0x35, 0x35, 0x35),
            danger: c(0xee, 0x53, 0x96),
            chrome: z,
            alt: z,
            row_hover: z,
            syntax: Syntax::classic(true),
            warn: z,
            strong: false,
        },
        ThemeName::HorizonLight => Palette {
            dark: false,
            bg: c(0xfa, 0xda, 0xd1),
            panel: c(0xfd, 0xf0, 0xed),
            sidebar: c(0xf9, 0xe4, 0xdf),
            raised: c(0xff, 0xf8, 0xf6),
            hover: c(0xf9, 0xe3, 0xde),
            selected: c(0xf6, 0xd0, 0xc7),
            cursor: c(0xf2, 0xbf, 0xb3),
            accent: c(0xd6, 0x3c, 0x63),
            text: c(0x1c, 0x1e, 0x26),
            text_dim: c(0x7a, 0x6f, 0x6c),
            border: c(0xf2, 0xd8, 0xd1),
            danger: c(0xe3, 0x3e, 0x5a),
            chrome: z,
            alt: z,
            row_hover: z,
            syntax: Syntax::classic(false),
            warn: z,
            strong: false,
        },
        ThemeName::HighContrastDark => Palette {
            dark: true,
            bg: c(0x00, 0x00, 0x00),
            panel: c(0x00, 0x00, 0x00),
            sidebar: c(0x0a, 0x0a, 0x0a),
            raised: c(0x14, 0x14, 0x14),
            hover: c(0x33, 0x33, 0x33),
            selected: c(0xff, 0xd4, 0x00),
            cursor: c(0xff, 0xe9, 0x5c),
            accent: c(0x4c, 0xc9, 0xff),
            text: c(0xff, 0xff, 0xff),
            text_dim: c(0xc8, 0xc8, 0xc8),
            border: c(0xff, 0xff, 0xff),
            danger: c(0xff, 0x7a, 0x7a),
            chrome: z,
            alt: z,
            row_hover: z,
            syntax: Syntax::classic(true),
            warn: z,
            strong: true,
        },
    }
}

pub fn apply(ctx: &egui::Context, p: &Palette, font_size: f32, spacing: f32, animations: bool) {
    let mut v = if p.dark { egui::Visuals::dark() } else { egui::Visuals::light() };
    v.panel_fill = p.panel;
    v.window_fill = p.raised;
    v.extreme_bg_color = p.bg;
    v.faint_bg_color = p.raised;
    v.override_text_color = Some(p.text);
    v.hyperlink_color = p.accent;
    v.selection.bg_fill = p.selected;
    v.selection.stroke = Stroke::new(1.0, p.accent);
    v.window_stroke = Stroke::new(1.0, p.border);
    // Mochi: large-radius dialogs and menus, pill-shaped buttons and fields.
    v.window_corner_radius = CornerRadius::same(crate::mochi::POPUP_R);
    v.menu_corner_radius = CornerRadius::same(crate::mochi::INNER_R);
    for w in [&mut v.widgets.noninteractive, &mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active, &mut v.widgets.open] {
        w.corner_radius = CornerRadius::same(crate::mochi::INNER_R);
    }
    v.popup_shadow = egui::epaint::Shadow { offset: [0, 8], blur: 28, spread: 0, color: Color32::from_black_alpha(if p.dark { 110 } else { 40 }) };
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, p.border);
    v.widgets.noninteractive.fg_stroke = Stroke::new(1.0, p.text);
    // Tonal buttons: a soft container rather than bare text.
    v.widgets.inactive.weak_bg_fill = crate::mochi::mix(p.raised, p.hover, 0.5);
    // Slider rails, checkboxes and text fields sit on raised popups; keep them darker.
    v.widgets.inactive.bg_fill = p.bg;
    v.slider_trailing_fill = true;
    v.widgets.inactive.fg_stroke = Stroke::new(1.0, p.text);
    v.widgets.hovered.weak_bg_fill = p.hover;
    v.widgets.hovered.bg_fill = p.hover;
    v.widgets.hovered.bg_stroke = Stroke::NONE;
    v.widgets.active.weak_bg_fill = p.selected;
    v.widgets.active.bg_fill = p.selected;
    v.widgets.open.weak_bg_fill = p.hover;
    // Glyphs on whole pixels and unhinted, as text was drawn before egui 0.37: the same
    // look, and each glyph rasterised once rather than at four offsets through the hinting
    // interpreter. Left at their defaults, a dialog's first frame took 50 ms and more.
    v.text_options.subpixel_binning = false;
    v.text_options.font_hinting = false;
    // For both of egui's themes: it follows the system's, and a light Windows left its own
    // light tooltips and popups behind this palette's light text.
    ctx.all_styles_mut(|s| s.visuals = v.clone());
    ctx.all_styles_mut(|s| {
        use egui::{FontId, TextStyle};
        s.text_styles = [
            (TextStyle::Small, FontId::proportional(font_size - 2.5)),
            (TextStyle::Body, FontId::proportional(font_size)),
            (TextStyle::Button, FontId::proportional(font_size)),
            (TextStyle::Heading, FontId::proportional(font_size + 5.0)),
            (TextStyle::Monospace, FontId::monospace(font_size - 1.0)),
        ]
        .into();
        // Whole points: a fractional gap (9.6 at Spacing 1.6) puts every widget after it
        // between pixels, softening edges.
        s.spacing.item_spacing = vec2((6.0 * spacing).round(), (4.0 * spacing).round());
        s.spacing.button_padding = vec2((12.0 * spacing).round(), (3.0 * spacing).round());
        s.spacing.interact_size.y = (20.0 * spacing).round();
        s.animation_time = if animations { 0.12 } else { 0.0 };
        s.interaction.selectable_labels = false;
    });
}

/// Codepoints every Nerd Font has: the powerline branch, a house and a folder.
const NERD_CHARS: &str = ":charset=e0a0 f015 f07b";

/// From `fc-list` lines of style|family|file, a Nerd Font's regular face: the symbols-only
/// one first, then the full-size ones. A Mono face shrinks each icon into one cell, half
/// the size a prompt means it at; the terminal keeps text on its columns either way.
pub fn pick_nerd_font(list: &str) -> Option<&str> {
    let rank = |family: &str| match family {
        "Symbols Nerd Font" => 0,
        f if f.ends_with(" Nerd Font") => 1,
        "Symbols Nerd Font Mono" => 2,
        f if f.ends_with("Nerd Font Mono") => 3,
        _ => 4,
    };
    list.lines()
        .filter_map(|l| {
            let mut it = l.splitn(3, '|');
            Some((it.next()?, it.next()?, it.next()?))
        })
        .filter(|(style, ..)| *style == "Regular")
        .min_by_key(|&(_, family, file)| (rank(family), family, file))
        .map(|(.., file)| file)
}

/// Fonts come from the system (so text matches the desktop); a tiny embedded
/// Noto subset (OFL) is the last resort so the UI always renders.
pub fn install_fonts(ctx: &egui::Context, family: &str, mono_family: &str) {
    const SANS: &[u8] = include_bytes!("../assets/fallback-sans.ttf");
    const MONO: &[u8] = include_bytes!("../assets/fallback-mono.ttf");
    const SYMBOLS: &[u8] = include_bytes!("../assets/fallback-symbols.ttf");
    // The Nerd Font search (below) reads every font's character set: it runs meanwhile.
    // Windows and macOS have no fontconfig: their fonts come from the registry's list or
    // the font folders' (`fc_match`).
    let nerd_list = || if !cfg!(target_os = "linux") { None } else { std::process::Command::new("fc-list").args(["--format=%{style[0]}|%{family[0]}|%{file}\n", NERD_CHARS]).output().ok() };
    let nerd = std::thread::Builder::new().spawn(nerd_list).ok();
    // fontconfig's fallback order for sans-serif, with the languages each font covers:
    // one call, read meanwhile too.
    let sorted_list = || if !cfg!(target_os = "linux") { None } else { std::process::Command::new("fc-match").args(["-s", "sans-serif", "--format=%{file}\t%{lang}\n"]).output().ok() };
    let sorted = std::thread::Builder::new().spawn(sorted_list).ok();
    // System fonts are memory-mapped, not read: egui then uses the bytes in place (no
    // copy) and the kernel only pages in the glyph tables actually used, sharing them
    // with every other app (the CJK fallback alone is ~20 MB).
    let first = |paths: &[&str]| paths.iter().find_map(|p| map_font(std::path::Path::new(p)));
    #[cfg(target_os = "linux")]
    let fc_match = |family: &str| -> Option<&'static [u8]> {
        let out = std::process::Command::new("fc-match").args(["--format=%{file}", family]).output().ok()?;
        map_font(std::path::Path::new(String::from_utf8_lossy(&out.stdout).trim()))
    };
    #[cfg(windows)]
    let fc_match = |family: &str| -> Option<&'static [u8]> { map_font(&crate::compat::win::font_file(family)?) };
    #[cfg(target_os = "macos")]
    let fc_match = |family: &str| -> Option<&'static [u8]> { map_font(&crate::compat::mac::font_file(family)?) };
    let mut fonts = FontDefinitions::empty();
    let mut prop: Vec<String> = vec![];
    let mut mono: Vec<String> = vec![];
    let add = |fonts: &mut FontDefinitions, name: &str, bytes: &'static [u8], list: &mut Vec<String>| {
        fonts.font_data.insert(name.into(), FontData::from_static(bytes).into());
        list.push(name.into());
    };
    let custom = if family.trim().is_empty() { None } else { fc_match(family.trim()) };
    // The family the font came by, for its semibold below: the one asked for, else the
    // desktop's.
    let desktop_family = desktop_font_family();
    let named = if custom.is_some() { Some(family.trim().to_string()) } else { desktop_family.clone().or(Some("system-ui".into())) };
    // Follow the desktop's UI font: the GTK font setting, then
    // fontconfig's system-ui alias, then a list of common sans families.
    #[cfg(target_os = "linux")]
    let desktop = desktop_family.and_then(|f| fc_match(&f)).or_else(|| fc_match("system-ui"));
    // Windows and macOS: Exo 2, built in, in place of Segoe UI or San Francisco.
    #[cfg(not(target_os = "linux"))]
    let desktop: Option<&'static [u8]> = Some(include_bytes!("../assets/fonts/Exo2-VariableFont_wght.ttf"));
    let ui = custom.or(desktop).or_else(|| first(&[
        "/usr/share/fonts/inter/InterVariable.ttf",
        "/usr/share/fonts/inter/Inter-Regular.ttf",
        "/usr/share/fonts/TTF/Inter-Regular.ttf",
        "/usr/share/fonts/noto/NotoSans-Regular.ttf",
        "/usr/share/fonts/truetype/noto/NotoSans-Regular.ttf",
        "/usr/share/fonts/google-noto/NotoSans-Regular.ttf",
        "/usr/share/fonts/TTF/DejaVuSans.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
        "/usr/share/fonts/dejavu/DejaVuSans.ttf",
        "/usr/share/fonts/cantarell/Cantarell-VF.otf",
    ]))
    .or_else(|| fc_match("sans-serif"));
    if let Some(b) = ui {
        add(&mut fonts, "ui", b, &mut prop);
    }
    // A heavier weight of the same font, for titles, headers and labels: a variable font's
    // own weight axis set to 600 (one file holds every weight), else the family's semibold
    // file, else none and they stay regular. Never another family's: a title in a second
    // typeface beside the desktop's would look like a mistake.
    let semibold = ui.and_then(|b| {
        if let Some((lo, hi)) = weight_axis(b) {
            let mut d = FontData::from_static(b);
            d.tweak.coords = egui::epaint::text::VariationCoords::new([(b"wght", 600f32.clamp(lo, hi))]);
            return Some(d);
        }
        let from = if custom.is_some() || desktop.is_some() { named.as_deref() } else { None }?;
        let s = fc_match(&format!("{from}:weight=semibold"))?;
        (s.as_ptr() != b.as_ptr()).then(|| FontData::from_static(s))
    });
    // Symbols (arrows, stars, blocks) from the system when available.
    let symbols = first(&["/usr/share/fonts/noto/NotoSansSymbols2-Regular.ttf", "/usr/share/fonts/truetype/noto/NotoSansSymbols2-Regular.ttf", "/usr/share/fonts/TTF/DejaVuSans.ttf", "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"])
        .or_else(|| if cfg!(windows) { fc_match("Segoe UI Symbol") } else { None })
        .or_else(|| if cfg!(target_os = "macos") { first(&["/System/Library/Fonts/Apple Symbols.ttf"]) } else { None });
    if let Some(b) = symbols {
        add(&mut fonts, "symbols", b, &mut prop);
    }
    // Scripts the interface font has no letters for, each from the font the desktop's
    // other apps fall back to; before the monospace font, which may cover some of them
    // too and would set a Persian name in a typewriter face.
    let sorted = match sorted {
        Some(t) => t.join().ok().flatten(),
        None => sorted_list(),
    };
    // The same file maps to the same bytes, so a font already in the list isn't added twice.
    let mut have: Vec<*const u8> = [ui, symbols].into_iter().flatten().map(|b| b.as_ptr()).collect();
    let text = sorted.map(|o| String::from_utf8_lossy(&o.stdout).into_owned()).unwrap_or_default();
    // Windows: the fonts it ships for the scripts Segoe UI lacks (Indic, Thai, Khmer,
    // Burmese, Ethiopic, Tibetan, Georgian, Armenian are in these).
    #[cfg(windows)]
    let text = ["Nirmala UI", "Leelawadee UI", "Khmer UI", "Myanmar Text", "Ebrima", "Microsoft Himalaya", "Sylfaen"]
        .iter()
        .filter_map(|f| crate::compat::win::font_file(f))
        .map(|p| format!("{}\tfa\n", p.display()))
        .collect::<String>();
    #[cfg(windows)]
    let script_list: Vec<&str> = text.lines().filter_map(|l| l.split_once('\t')).map(|(f, _)| f).collect();
    #[cfg(target_os = "linux")]
    let script_list = script_fonts(&text);
    // macOS: the fonts it ships for the scripts Exo 2 lacks (Indic, Thai, Hebrew,
    // Armenian, Georgian, Ethiopic).
    #[cfg(target_os = "macos")]
    let _ = &text;
    #[cfg(target_os = "macos")]
    let script_list: Vec<String> = ["Kohinoor Devanagari", "Thonburi", "Arial Hebrew", "Mshtakan", "Noto Sans Georgian", "Kefa"]
        .iter()
        .filter_map(|f| crate::compat::mac::font_file(f))
        .map(|p| p.to_string_lossy().into_owned())
        .collect();
    #[cfg(target_os = "macos")]
    let script_list: Vec<&str> = script_list.iter().map(|s| s.as_str()).collect();
    for b in script_list.into_iter().filter_map(|f| map_font(std::path::Path::new(f))) {
        if !have.contains(&b.as_ptr()) {
            add(&mut fonts, &format!("script-{}", have.len()), b, &mut prop);
            have.push(b.as_ptr());
        }
    }
    let custom_mono = if mono_family.trim().is_empty() { None } else { fc_match(mono_family.trim()) };
    #[cfg(target_os = "linux")]
    let sys_mono = custom_mono.or_else(|| first(&[
        "/usr/share/fonts/noto/NotoSansMono-Regular.ttf",
        "/usr/share/fonts/truetype/noto/NotoSansMono-Regular.ttf",
        "/usr/share/fonts/TTF/DejaVuSansMono.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf",
        "/usr/share/fonts/TTF/Hack-Regular.ttf",
        "/usr/share/fonts/liberation/LiberationMono-Regular.ttf",
    ]))
    .or_else(|| fc_match("monospace"));
    // Windows and macOS: Hurmit Nerd Font Mono, built in (its Nerd Font icons serve shell
    // prompts too).
    #[cfg(not(target_os = "linux"))]
    let sys_mono = custom_mono.or(Some(include_bytes!("../assets/fonts/HurmitNerdFontMono-Regular.otf")));
    if let Some(b) = sys_mono {
        add(&mut fonts, "mono", b, &mut mono);
        prop.push("mono".into()); // box-drawing and arrows for proportional text too
    }
    // Mochi: Persian and Arabic names in Digi Hamishe, behind the UI and monospace fonts.
    let persian = crate::mochi::persian_font().and_then(|p| map_font(&p));
    // Windows: Vazirmatn, built in, when Digi Hamishe isn't installed (Exo 2 has no
    // Persian letters, and egui needs their joined forms, which Vazirmatn has).
    #[cfg(not(target_os = "linux"))]
    let persian = persian.or(Some(&include_bytes!("../assets/fonts/Vazirmatn-Regular.ttf")[..]));
    if let Some(b) = persian {
        add(&mut fonts, "persian", b, &mut prop);
        mono.push("persian".into());
    }
    // Shell prompts and system summaries draw icons from the Nerd Fonts' private-use
    // range, which no ordinary font fills: a Nerd Font on the system does, in the terminal.
    let nerd = match nerd {
        Some(t) => t.join().ok().flatten(),
        None => nerd_list(),
    };
    if let Some(b) = nerd.and_then(|o| pick_nerd_font(&String::from_utf8_lossy(&o.stdout)).and_then(|f| map_font(std::path::Path::new(f)))) {
        add(&mut fonts, "nerd", b, &mut mono);
    }
    #[cfg(windows)]
    let cjk: Vec<std::path::PathBuf> = ["Microsoft YaHei", "Yu Gothic", "Malgun Gothic"].iter().filter_map(|f| crate::compat::win::font_file(f)).collect();
    #[cfg(target_os = "macos")]
    let cjk: Vec<std::path::PathBuf> = ["/System/Library/Fonts/PingFang.ttc", "/System/Library/Fonts/Hiragino Sans GB.ttc", "/System/Library/Fonts/AppleSDGothicNeo.ttc"].map(std::path::PathBuf::from).to_vec();
    #[cfg(target_os = "linux")]
    let cjk: Vec<std::path::PathBuf> = ["/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc", "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc"].map(std::path::PathBuf::from).to_vec();
    for p in &cjk {
        if let Some(b) = map_font(p) {
            add(&mut fonts, "cjk", b, &mut prop);
            break;
        }
    }
    for (name, bytes) in [("fb-sans", SANS), ("fb-mono", MONO), ("fb-symbols", SYMBOLS)] {
        fonts.font_data.insert(name.into(), FontData::from_static(bytes).into());
    }
    prop.extend(["fb-sans", "fb-symbols", "fb-mono"].map(String::from));
    mono.push("fb-mono".into());
    mono.extend(prop.iter().filter(|n| *n != "mono").cloned());
    // The semibold family falls back as the regular one does, for what its font lacks.
    let mut semi: Vec<String> = prop.iter().filter(|n| *n != "ui").cloned().collect();
    match semibold {
        Some(d) => {
            fonts.font_data.insert("ui-semibold".into(), d.into());
            semi.insert(0, "ui-semibold".into());
        }
        None => semi.insert(0, "ui".into()),
    }
    fonts.families.insert(FontFamily::Name("semibold".into()), semi);
    fonts.families.insert(FontFamily::Proportional, prop);
    // Mochi: the terminal in Vazuntu Mono, which has Persian letters on the same grid as
    // its Latin ones; the monospace fonts behind it for what it lacks.
    let mut term = mono.clone();
    // Built in for when it isn't installed.
    let vazuntu = crate::mochi::terminal_font().and_then(|p| map_font(&p)).unwrap_or(include_bytes!("../assets/fonts/VazuntuMono-Regular.ttf"));
    fonts.font_data.insert("terminal".into(), FontData::from_static(vazuntu).into());
    term.insert(0, "terminal".into());
    fonts.families.insert(FontFamily::Name("terminal".into()), term);
    fonts.families.insert(FontFamily::Monospace, mono);
    ctx.set_fonts(fonts);
}

/// Languages whose script an interface font often lacks, one for each script: Persian
/// (its letters are Arabic's and four more), Urdu, Hebrew, the Indic scripts, Thai, Lao,
/// Khmer, Burmese, Georgian, Armenian, Ethiopic and Tibetan.
#[cfg_attr(target_os = "macos", allow(dead_code))]
const SCRIPT_LANGS: [&str; 20] = ["fa", "ur", "he", "hi", "bn", "pa", "gu", "ta", "te", "kn", "ml", "si", "th", "lo", "km", "my", "ka", "hy", "am", "bo"];

/// From fontconfig's sorted fallback list (`file<TAB>lang|lang|...` lines), the first font
/// for each of `SCRIPT_LANGS`, in the list's order and each file once.
#[cfg_attr(target_os = "macos", allow(dead_code))]
pub fn script_fonts(sorted: &str) -> Vec<&str> {
    let fonts: Vec<(&str, &str)> = sorted.lines().filter_map(|l| l.split_once('\t')).collect();
    let mut out: Vec<&str> = vec![];
    for lang in SCRIPT_LANGS {
        if let Some((file, _)) = fonts.iter().find(|(_, langs)| langs.split('|').any(|l| l == lang))
            && !out.contains(file)
        {
            out.push(file);
        }
    }
    // In the list's own order: the desktop's preference among them stands.
    out.sort_by_key(|f| fonts.iter().position(|(g, _)| g == f));
    out
}

/// The interface font a weight heavier (`install_fonts`), for titles, headers and labels.
pub fn semibold(size: f32) -> egui::FontId {
    egui::FontId::new(size, FontFamily::Name("semibold".into()))
}

/// A variable font's weight axis, its lowest and highest values.
fn weight_axis(b: &[u8]) -> Option<(f32, f32)> {
    use ab_glyph::VariableFont;
    let f = ab_glyph::FontRef::try_from_slice(b).ok()?;
    f.variations().into_iter().find(|a| &a.tag == b"wght").map(|a| (a.min_value, a.max_value))
}

// ---------------------------------------------------------------- icons

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FileCat {
    Folder,
    Image,
    Video,
    Audio,
    Archive,
    Code,
    Doc,
    Text,
    Sheet,
    Slides,
    Pdf,
    Font,
    Disk,
    Book,
    Exec,
    Other,
}

pub fn categorize(ext: &str, is_dir: bool, exec: bool) -> FileCat {
    if is_dir {
        return FileCat::Folder;
    }
    match ext {
        "png" | "jpg" | "jpeg" | "gif" | "bmp" | "webp" | "svg" | "ico" | "tif" | "tiff" | "heic" | "avif" | "psd" | "xcf" => FileCat::Image,
        "mp4" | "mkv" | "webm" | "mov" | "avi" | "wmv" | "flv" | "m4v" => FileCat::Video,
        "mp3" | "flac" | "wav" | "ogg" | "opus" | "m4a" | "aac" | "wma" => FileCat::Audio,
        "zip" | "tar" | "gz" | "xz" | "zst" | "bz2" | "7z" | "rar" | "tgz" | "txz" | "lz" | "lzma" | "cab" | "deb" | "rpm" | "pkg" | "apk" | "jar" | "whl" | "crate" => FileCat::Archive,
        "iso" | "img" | "dmg" | "qcow2" | "vmdk" | "vdi" | "vhd" | "vhdx" | "appimage" | "flatpak" | "snap" => FileCat::Disk,
        "rs" | "c" | "h" | "cpp" | "cc" | "hpp" | "py" | "js" | "mjs" | "ts" | "tsx" | "jsx" | "go" | "java" | "kt" | "rb" | "php" | "sh" | "bash" | "fish" | "zsh" | "lua" | "json" | "toml" | "yaml" | "yml" | "xml" | "html" | "htm" | "css" | "scss" | "sql" | "zig" | "cs" | "swift" | "conf" | "ini" | "cfg" | "vue" | "svelte" | "dart" | "hs" | "ex" | "nix" | "cmake" | "mk" | "gradle" | "diff" | "patch" => FileCat::Code,
        "txt" | "md" | "markdown" | "log" | "nfo" | "rst" | "org" | "srt" | "vtt" => FileCat::Text,
        "doc" | "docx" | "odt" | "rtf" | "tex" | "pages" => FileCat::Doc,
        "xls" | "xlsx" | "ods" | "csv" | "tsv" | "numbers" => FileCat::Sheet,
        "ppt" | "pptx" | "odp" | "key" => FileCat::Slides,
        "epub" | "mobi" | "azw3" | "djvu" | "fb2" | "cbz" | "cbr" => FileCat::Book,
        "ttf" | "otf" | "woff" | "woff2" | "ttc" | "pfb" => FileCat::Font,
        "pdf" => FileCat::Pdf,
        _ if exec => FileCat::Exec,
        _ => FileCat::Other,
    }
}

pub fn cat_color(c: FileCat) -> Color32 {
    let c32 = Color32::from_rgb;
    match c {
        FileCat::Folder => c32(0xf2, 0xc0, 0x4f),
        FileCat::Image => c32(0x4f, 0xc3, 0x8a),
        FileCat::Video => c32(0xe0, 0x5f, 0x8a),
        FileCat::Audio => c32(0xb0, 0x7c, 0xf0),
        FileCat::Archive => c32(0xd9, 0x8a, 0x4a),
        FileCat::Code => c32(0x58, 0xb4, 0xe8),
        FileCat::Doc => c32(0x4a, 0x86, 0xe8),
        FileCat::Text => c32(0xa8, 0xb2, 0xc2),
        FileCat::Sheet => c32(0x3f, 0xb3, 0x6b),
        FileCat::Slides => c32(0xf0, 0x8a, 0x3c),
        FileCat::Font => c32(0xd0, 0x6d, 0xc8),
        FileCat::Disk => c32(0x7f, 0x8f, 0xa8),
        FileCat::Book => c32(0xc9, 0x7b, 0x52),
        FileCat::Pdf => c32(0xe8, 0x5a, 0x4f),
        FileCat::Exec => c32(0x7c, 0xd6, 0x5a),
        FileCat::Other => c32(0x8a, 0x93, 0xa3),
    }
}

/// Draw a folder or document glyph centered in `rect`.
/// Maia's own folder, in `col`: the theme's folder colour, or a folder's colour label.
pub fn paint_folder(painter: &Painter, rect: Rect, col: Color32) {
    let s = rect.width().min(rect.height());
    let c = rect.center();
    let w = s * 0.92;
    let h = s * 0.72;
    let r = Rect::from_center_size(c + vec2(0.0, s * 0.04), vec2(w, h));
    let tab = Rect::from_min_size(r.min - vec2(0.0, s * 0.08), vec2(w * 0.42, s * 0.2));
    let rad = CornerRadius::same((s * 0.08).max(1.0) as u8);
    painter.rect_filled(tab, rad, col.gamma_multiply(0.75));
    painter.rect_filled(r, rad, col);
    let front = Rect::from_min_max(pos2(r.min.x, r.min.y + h * 0.22), r.max);
    painter.rect_filled(front, rad, lighten(col, 0.12));
}

pub fn paint_icon(painter: &Painter, rect: Rect, cat: FileCat, ext: &str, is_link: bool) {
    let s = rect.width().min(rect.height());
    let c = rect.center();
    let col = cat_color(cat);
    if cat == FileCat::Folder {
        paint_folder(painter, rect, col);
    } else {
        let w = s * 0.72;
        let h = s * 0.92;
        let r = Rect::from_center_size(c, vec2(w, h));
        let fold = s * 0.24;
        let pts = vec![
            r.left_top(),
            pos2(r.right() - fold, r.top()),
            pos2(r.right(), r.top() + fold),
            r.right_bottom(),
            r.left_bottom(),
        ];
        painter.add(Shape::convex_polygon(pts, col.gamma_multiply(0.9), Stroke::NONE));
        painter.add(Shape::convex_polygon(
            vec![pos2(r.right() - fold, r.top()), pos2(r.right(), r.top() + fold), pos2(r.right() - fold, r.top() + fold)],
            lighten(col, 0.35),
            Stroke::NONE,
        ));
        // A symbol for the kind of file, drawn on the page.
        if s >= 20.0 {
            let k = s * 0.22;
            let m = pos2(c.x, r.top() + h * (if s >= 28.0 && !ext.is_empty() { 0.42 } else { 0.55 }));
            let ink = Color32::from_rgba_unmultiplied(255, 255, 255, 215);
            let st = Stroke::new((s / 22.0).max(1.0), ink);
            let pt = |x: f32, y: f32| m + vec2(x * k, y * k);
            match cat {
                FileCat::Image => {
                    painter.add(Shape::convex_polygon(vec![pt(-1.1, 0.8), pt(-0.2, -0.4), pt(0.4, 0.3), pt(0.7, 0.0), pt(1.1, 0.8)], ink, Stroke::NONE));
                    painter.circle_filled(pt(0.6, -0.6), k * 0.25, ink);
                }
                FileCat::Video => {
                    painter.add(Shape::convex_polygon(vec![pt(-0.6, -0.8), pt(0.9, 0.0), pt(-0.6, 0.8)], ink, Stroke::NONE));
                }
                FileCat::Audio => {
                    painter.line_segment([pt(-0.3, 0.6), pt(-0.3, -0.8)], st);
                    painter.line_segment([pt(-0.3, -0.8), pt(0.7, -1.0)], st);
                    painter.line_segment([pt(0.7, -1.0), pt(0.7, 0.4)], st);
                    painter.circle_filled(pt(-0.55, 0.65), k * 0.32, ink);
                    painter.circle_filled(pt(0.45, 0.45), k * 0.32, ink);
                }
                FileCat::Archive => {
                    for i in 0..4 {
                        let y = -1.0 + i as f32 * 0.45;
                        painter.line_segment([pt(-0.25, y), pt(0.25, y)], st);
                    }
                    painter.rect_stroke(Rect::from_min_max(pt(-0.35, 0.8), pt(0.35, 1.3)), CornerRadius::same(1), st, StrokeKind::Middle);
                }
                FileCat::Code => {
                    painter.add(Shape::line(vec![pt(-0.4, -0.6), pt(-1.0, 0.0), pt(-0.4, 0.6)], st));
                    painter.add(Shape::line(vec![pt(0.4, -0.6), pt(1.0, 0.0), pt(0.4, 0.6)], st));
                    painter.line_segment([pt(0.2, -0.8), pt(-0.2, 0.8)], st);
                }
                FileCat::Text | FileCat::Doc => {
                    for (i, w) in [1.0f32, 0.7, 1.0, 0.55].iter().enumerate() {
                        let y = -0.75 + i as f32 * 0.5;
                        painter.line_segment([pt(-0.9, y), pt(-0.9 + 1.8 * w, y)], st);
                    }
                }
                FileCat::Sheet => {
                    painter.rect_stroke(Rect::from_min_max(pt(-0.9, -0.8), pt(0.9, 0.8)), CornerRadius::same(1), st, StrokeKind::Middle);
                    painter.line_segment([pt(-0.9, 0.0), pt(0.9, 0.0)], st);
                    painter.line_segment([pt(-0.2, -0.8), pt(-0.2, 0.8)], st);
                }
                FileCat::Slides => {
                    for (i, hgt) in [0.6f32, 1.2, 0.9].iter().enumerate() {
                        let x = -0.75 + i as f32 * 0.6;
                        painter.rect_filled(Rect::from_min_max(pt(x, 0.8 - hgt), pt(x + 0.35, 0.8)), CornerRadius::ZERO, ink);
                    }
                }
                FileCat::Pdf => {
                    painter.add(Shape::closed_line(vec![pt(0.0, -1.0), pt(0.9, 0.7), pt(-0.9, 0.7)], st));
                }
                FileCat::Font => {
                    painter.text(m, egui::Align2::CENTER_CENTER, "Aa", egui::FontId::proportional(k * 1.9), ink);
                }
                FileCat::Disk => {
                    painter.circle_stroke(m, k * 1.0, st);
                    painter.circle_filled(m, k * 0.25, ink);
                }
                FileCat::Book => {
                    painter.add(Shape::closed_line(vec![pt(-1.0, -0.7), pt(0.0, -0.45), pt(1.0, -0.7), pt(1.0, 0.8), pt(0.0, 1.0), pt(-1.0, 0.8)], st));
                    painter.line_segment([pt(0.0, -0.45), pt(0.0, 1.0)], st);
                }
                FileCat::Exec => {
                    painter.add(Shape::line(vec![pt(-0.9, -0.6), pt(-0.2, 0.0), pt(-0.9, 0.6)], st));
                    painter.line_segment([pt(0.0, 0.7), pt(0.9, 0.7)], st);
                }
                _ => {}
            }
        }
        if s >= 28.0 && !ext.is_empty() {
            let label: String = ext.chars().take(4).collect::<String>().to_uppercase();
            painter.text(
                pos2(c.x, r.bottom() - s * 0.17),
                egui::Align2::CENTER_CENTER,
                label,
                egui::FontId::proportional((s * 0.18).clamp(7.0, 20.0)),
                Color32::from_rgba_unmultiplied(0, 0, 0, 160),
            );
        }
    }
    if is_link {
        paint_link_badge(painter, rect);
    }
}

/// The small arrow in an icon's lower left corner that says it is a link.
pub fn paint_link_badge(painter: &Painter, rect: Rect) {
    let s = rect.width().min(rect.height());
    let a = Rect::from_min_size(pos2(rect.left(), rect.bottom() - s * 0.38), Vec2::splat(s * 0.38));
    painter.rect(a, CornerRadius::same(2), Color32::WHITE, Stroke::new(1.0, Color32::DARK_GRAY), StrokeKind::Inside);
    painter.line_segment([a.left_bottom() + vec2(s * 0.08, -s * 0.08), a.right_top() + vec2(-s * 0.08, s * 0.08)], Stroke::new(1.5, Color32::BLACK));
}

fn lighten(c: Color32, t: f32) -> Color32 {
    let f = |v: u8| (v as f32 + (255.0 - v as f32) * t) as u8;
    Color32::from_rgb(f(c.r()), f(c.g()), f(c.b()))
}

/// Small line-art glyphs for the sidebar & toolbar.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Glyph {
    Home,
    Desktop,
    Docs,
    Down,
    Pics,
    Music,
    Video,
    Drive,
    Trash,
    Pin,
    Root,
    Back,
    Forward,
    Up,
    Refresh,
    Split,
    Search,
    Eye,
    Plus,
    Close,
    Clock,
    Bookmark,
    Folder,
    Monitor,
    CollapseLeft,
    Menu,
    ChevronRight,
    ChevronDown,
    Lock,
    LockOpen,
    Usb,
    Eject,
    Globe,
    Phone,
    Wrap,
    Tag,
    Cloud,
    ChevronUp,
    List,
    ListTree,
    Maximize,
    Code,
    Table,
    Blame,
    Follow,
    Copy,
}

/// Draw an interface icon by name (symbols.rs), centred in `rect` and spanning its shorter
/// side. False when there is no such icon.
pub fn paint_symbol(painter: &Painter, rect: Rect, name: &str, col: Color32) -> bool {
    crate::symbols::paint(painter, rect, name, col)
}

/// The icon for each interface glyph.
fn glyph_name(g: Glyph) -> &'static str {
    match g {
        Glyph::Home => "house",
        Glyph::Desktop => "monitor",
        Glyph::Docs => "file-text",
        Glyph::Down => "download",
        Glyph::Pics => "image",
        Glyph::Music => "music",
        Glyph::Video => "video",
        Glyph::Drive => "hard-drive",
        Glyph::Trash => "trash-2",
        Glyph::Pin => "pin",
        Glyph::Root => "slash",
        Glyph::Back => "arrow-left",
        Glyph::Forward => "arrow-right",
        Glyph::ChevronRight => "chevron-right",
        Glyph::ChevronDown => "chevron-down",
        Glyph::ChevronUp => "chevron-up",
        Glyph::Lock => "lock",
        Glyph::LockOpen => "lock-open",
        Glyph::Up => "arrow-up",
        Glyph::Refresh => "refresh",
        Glyph::Split => "columns-2",
        Glyph::Search => "search",
        Glyph::Eye => "scan-eye",
        Glyph::Plus => "plus",
        Glyph::Close => "x",
        Glyph::Clock => "clock",
        Glyph::Bookmark => "bookmark",
        Glyph::Folder => "folder",
        Glyph::Monitor => "computer",
        Glyph::CollapseLeft => "panel-left-close",
        Glyph::Menu => "menu",
        Glyph::Usb => "usb",
        Glyph::Eject => "eject",
        Glyph::Globe => "globe",
        Glyph::Phone => "smartphone",
        Glyph::Wrap => "wrap",
        Glyph::Tag => "tag",
        Glyph::Cloud => "cloud",
        Glyph::List => "list",
        Glyph::ListTree => "list-tree",
        Glyph::Maximize => "maximize-2",
        Glyph::Code => "code",
        Glyph::Table => "table",
        Glyph::Blame => "blame",
        Glyph::Follow => "follow",
        Glyph::Copy => "copy",
    }
}

pub fn paint_glyph(painter: &Painter, rect: Rect, g: Glyph, col: Color32) {
    paint_symbol(painter, rect, glyph_name(g), col);
}

/// A glyph large, as an empty state shows one: the two-tone drawing where the set has one.
pub fn paint_glyph_large(painter: &Painter, rect: Rect, g: Glyph, col: Color32) {
    let name = glyph_name(g);
    if !paint_symbol(painter, rect, &format!("{name}@duo"), col) {
        paint_symbol(painter, rect, name, col);
    }
}

/// Family name of the desktop UI font (GNOME/GTK setting), without the size.
fn desktop_font_family() -> Option<String> {
    let raw = std::process::Command::new("gsettings")
        .args(["get", "org.gnome.desktop.interface", "font-name"])
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().trim_matches('\'').to_string())
        .filter(|s| !s.is_empty())
        .or_else(|| {
            let cfg = dirs::config_dir()?;
            ["gtk-4.0/settings.ini", "gtk-3.0/settings.ini"].iter().find_map(|f| {
                std::fs::read_to_string(cfg.join(f)).ok()?.lines().find_map(|l| l.trim().strip_prefix("gtk-font-name=").map(|v| v.trim().trim_matches('"').to_string()))
            })
        })?;
    // "Google Sans Flex 11" -> "Google Sans Flex"
    let fam = raw.rsplit_once(' ').filter(|(_, size)| size.parse::<f32>().is_ok()).map(|(f, _)| f.to_string()).unwrap_or(raw);
    (!fam.is_empty()).then_some(fam)
}

/// The file starts as a TrueType, OpenType or collection font does: a tool that answers
/// with something else (a program, a folder) must not reach the font parser, which panics.
fn is_font_file(f: &std::fs::File) -> bool {
    use std::io::{Read as _, Seek as _};
    let mut magic = [0u8; 4];
    let mut r = f;
    let ok = r.read_exact(&mut magic).is_ok() && matches!(&magic, [0, 1, 0, 0] | b"OTTO" | b"true" | b"ttcf");
    let _ = r.rewind();
    ok
}

/// Read-only shared mapping of a font file, kept for the life of the process (and reused
/// if the same file is requested again, e.g. after a font option change).
fn map_font(path: &std::path::Path) -> Option<&'static [u8]> {
    #[cfg(unix)]
    use std::os::fd::AsRawFd;
    static MAPS: std::sync::Mutex<Vec<(std::path::PathBuf, usize, usize)>> = std::sync::Mutex::new(Vec::new());
    let canon = std::fs::canonicalize(path).ok()?;
    let mut maps = MAPS.lock().ok()?;
    if let Some(&(_, ptr, len)) = maps.iter().find(|(p, ..)| *p == canon) {
        return Some(unsafe { std::slice::from_raw_parts(ptr as *const u8, len) });
    }
    let f = std::fs::File::open(&canon).ok()?;
    let len = f.metadata().ok()?.len() as usize;
    if len < 12 || !is_font_file(&f) {
        return None;
    }
    #[cfg(unix)]
    let ptr = unsafe { libc::mmap(std::ptr::null_mut(), len, libc::PROT_READ, libc::MAP_SHARED, f.as_raw_fd(), 0) };
    #[cfg(unix)]
    if ptr == libc::MAP_FAILED {
        return None;
    }
    // Windows: read once into memory that is never freed, like the mapping it stands for.
    #[cfg(windows)]
    let ptr = {
        use std::io::Read as _;
        let mut v = Vec::with_capacity(len);
        (&f).take(len as u64).read_to_end(&mut v).ok()?;
        if v.len() != len {
            return None;
        }
        Box::leak(v.into_boxed_slice()).as_ptr()
    };
    maps.push((canon, ptr as usize, len));
    Some(unsafe { std::slice::from_raw_parts(ptr as *const u8, len) })
}
