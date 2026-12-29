use crate::{
    builtin::BuiltinValueSpec,
    parameters::{LABEL_PARAMS, ParamSpec},
};

#[derive(Debug, Clone, Copy)]
pub struct DirectiveSpec {
    pub name: &'static str,
    pub detail: &'static str,
    pub snippet: &'static str,
    pub doc: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DirectiveKind {
    File,
    Page,
    Block,
    System,
    Style,
    Key,
    Tempo,
    Verses,
    Voice,
    Midi,
    Row,
    Label,
}

impl DirectiveKind {
    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "file" => Some(Self::File),
            "page" => Some(Self::Page),
            "header" | "footer" => Some(Self::Block),
            "system" => Some(Self::System),
            "style" => Some(Self::Style),
            "header-row" | "footer-row" | "extra-row" => Some(Self::Row),
            "key" => Some(Self::Key),
            "tempo" => Some(Self::Tempo),
            "verses" => Some(Self::Verses),
            "voice" => Some(Self::Voice),
            "midi" => Some(Self::Midi),
            "label" => Some(Self::Label),
            _ => None,
        }
    }

    pub fn params(&self) -> &'static [ParamSpec] {
        match self {
            Self::File => FILE_PARAMS,
            Self::Page => PAGE_PARAMS,
            Self::Block => BLOCK_PARAMS,
            Self::System => SYSTEM_PARAMS,
            Self::Style => STYLE_PARAMS,
            Self::Row => ROW_PARAMS,
            Self::Key => KEY_PARAMS,
            Self::Tempo => TEMPO_PARAMS,
            Self::Verses => VERSES_PARAMS,
            Self::Voice => VOICE_PARAMS,
            Self::Midi => MIDI_PARAMS,
            Self::Label => LABEL_PARAMS,
        }
    }
}

pub const DIRECTIVES: &[DirectiveSpec] = &[
    DirectiveSpec {
        name: "file",
        detail: "directive",
        snippet: "file toolchain=\"${1:0.1.0-beta.2}\"",
        doc: "Declares file-level metadata.",
    },
    DirectiveSpec {
        name: "page",
        detail: "styling directive",
        snippet: "page ",
        doc: "Sets the page size and margins.",
    },
    DirectiveSpec {
        name: "header",
        detail: "styling directive",
        snippet: "header ",
        doc: "Sets the spacing around the header.",
    },
    DirectiveSpec {
        name: "system",
        detail: "styling directive",
        snippet: "system ",
        doc: "Sets the spacing and column grid of each system.",
    },
    DirectiveSpec {
        name: "style",
        detail: "styling directive",
        snippet: "style name=\"${1:title-text}\" | ${0}",
        doc: "Changes the font, color, and spacing of a text style.",
    },
    DirectiveSpec {
        name: "key",
        detail: "styling directive",
        snippet: "key prefix=${1:\"Do:\"}",
        doc: "Sets the prefix text for key changes.",
    },
    DirectiveSpec {
        name: "tempo",
        detail: "styling directive",
        snippet: "tempo value={${1:100}} | text=\"${2:Moderato.}\"",
        doc: "Sets the text label for a BPM value.",
    },
    DirectiveSpec {
        name: "header-row",
        detail: "styling directive",
        snippet: "header-row ",
        doc: "Replaces the default header layout with a custom row.",
    },
    DirectiveSpec {
        name: "footer-row",
        detail: "styling directive",
        snippet: "footer-row ",
        doc: "Replaces the default footer layout with a custom row.",
    },
    DirectiveSpec {
        name: "extra-row",
        detail: "styling directive",
        snippet: "extra-row ",
        doc: "Adds a custom row after the last system.",
    },
    DirectiveSpec {
        name: "verses",
        detail: "render directive",
        snippet: "verses include={${1:1}}",
        doc: "Filters the verses rendered.",
    },
    DirectiveSpec {
        name: "voice",
        detail: "render directive",
        snippet: "voice include={${1:1}}",
        doc: "Filters the voices rendered.",
    },
    DirectiveSpec {
        name: "midi",
        detail: "playback directive",
        snippet: "midi staccato={${1:0.5}} | fermata={${2:0}} | marcato={${3:20}}",
        doc: "Configures MIDI articulation behavior and dynamic velocities.",
    },
    DirectiveSpec {
        name: "label",
        detail: "section directive",
        snippet: "label text=\"${1:Label}\" | index={${2:0}}",
        doc: "Attaches an arbitrary label to a note in the section.",
    },
];

pub const FILE_PARAMS: &[ParamSpec] = &[ParamSpec {
    name: "toolchain",
    type_str: "string",
    snippet: "toolchain=\"${1:0.1.0-beta.2}\"",
    doc: "Compiler toolchain version targeted by this file.",
}];

pub const PAGE_PARAMS: &[ParamSpec] = &[
    ParamSpec {
        name: "width",
        type_str: "number",
        snippet: "width={${1:794}}",
        doc: "Page width in SVG user units. Must be positive.",
    },
    ParamSpec {
        name: "height",
        type_str: "number",
        snippet: "height={${1:1123}}",
        doc: "Page height in SVG user units. Must be positive.",
    },
    ParamSpec {
        name: "margin",
        type_str: "number",
        snippet: "margin={${1:56.7}}",
        doc: "Margin on all sides.",
    },
    ParamSpec {
        name: "margin-top",
        type_str: "number",
        snippet: "margin-top={${1:56.7}}",
        doc: "Margin on the top side.",
    },
    ParamSpec {
        name: "margin-right",
        type_str: "number",
        snippet: "margin-right={${1:56.7}}",
        doc: "Margin on the right side.",
    },
    ParamSpec {
        name: "margin-bottom",
        type_str: "number",
        snippet: "margin-bottom={${1:56.7}}",
        doc: "Margin on the bottom side.",
    },
    ParamSpec {
        name: "margin-left",
        type_str: "number",
        snippet: "margin-left={${1:56.7}}",
        doc: "Margin on the left side.",
    },
    ParamSpec {
        name: "margin-x",
        type_str: "number",
        snippet: "margin-x={${1:56.7}}",
        doc: "Horizontal margin (left and right).",
    },
    ParamSpec {
        name: "margin-y",
        type_str: "number",
        snippet: "margin-y={${1:56.7}}",
        doc: "Vertical margin (top and bottom).",
    },
];

pub const BLOCK_PARAMS: &[ParamSpec] = &[
    ParamSpec {
        name: "margin",
        type_str: "number",
        snippet: "margin={${1:0}}",
        doc: "Margin on all sides.",
    },
    ParamSpec {
        name: "margin-top",
        type_str: "number",
        snippet: "margin-top={${1:0}}",
        doc: "Margin on the top side.",
    },
    ParamSpec {
        name: "margin-right",
        type_str: "number",
        snippet: "margin-right={${1:0}}",
        doc: "Margin on the right side.",
    },
    ParamSpec {
        name: "margin-bottom",
        type_str: "number",
        snippet: "margin-bottom={${1:0}}",
        doc: "Margin on the bottom side.",
    },
    ParamSpec {
        name: "margin-left",
        type_str: "number",
        snippet: "margin-left={${1:0}}",
        doc: "Margin on the left side.",
    },
    ParamSpec {
        name: "margin-x",
        type_str: "number",
        snippet: "margin-x={${1:0}}",
        doc: "Horizontal margin (left and right).",
    },
    ParamSpec {
        name: "margin-y",
        type_str: "number",
        snippet: "margin-y={${1:0}}",
        doc: "Vertical margin (top and bottom).",
    },
    ParamSpec {
        name: "padding",
        type_str: "number",
        snippet: "padding={${1:0}}",
        doc: "Padding on all sides.",
    },
    ParamSpec {
        name: "padding-top",
        type_str: "number",
        snippet: "padding-top={${1:0}}",
        doc: "Padding on the top side.",
    },
    ParamSpec {
        name: "padding-right",
        type_str: "number",
        snippet: "padding-right={${1:0}}",
        doc: "Padding on the right side.",
    },
    ParamSpec {
        name: "padding-bottom",
        type_str: "number",
        snippet: "padding-bottom={${1:0}}",
        doc: "Padding on the bottom side.",
    },
    ParamSpec {
        name: "padding-left",
        type_str: "number",
        snippet: "padding-left={${1:0}}",
        doc: "Padding on the left side.",
    },
    ParamSpec {
        name: "padding-x",
        type_str: "number",
        snippet: "padding-x={${1:0}}",
        doc: "Horizontal padding (left and right).",
    },
    ParamSpec {
        name: "padding-y",
        type_str: "number",
        snippet: "padding-y={${1:0}}",
        doc: "Vertical padding (top and bottom).",
    },
    ParamSpec {
        name: "border",
        type_str: "number",
        snippet: "border={${1:0}}",
        doc: "Border on all sides.",
    },
    ParamSpec {
        name: "border-top",
        type_str: "number",
        snippet: "border-top={${1:0}}",
        doc: "Border on the top side.",
    },
    ParamSpec {
        name: "border-right",
        type_str: "number",
        snippet: "border-right={${1:0}}",
        doc: "Border on the right side.",
    },
    ParamSpec {
        name: "border-bottom",
        type_str: "number",
        snippet: "border-bottom={${1:0}}",
        doc: "Border on the bottom side.",
    },
    ParamSpec {
        name: "border-left",
        type_str: "number",
        snippet: "border-left={${1:0}}",
        doc: "Border on the left side.",
    },
    ParamSpec {
        name: "border-x",
        type_str: "number",
        snippet: "border-x={${1:0}}",
        doc: "Horizontal border (left and right).",
    },
    ParamSpec {
        name: "border-y",
        type_str: "number",
        snippet: "border-y={${1:0}}",
        doc: "Vertical border (top and bottom).",
    },
    ParamSpec {
        name: "border-color",
        type_str: "string",
        snippet: "border-color=\"${1:#000000}\"",
        doc: "Border color.",
    },
];

pub const SYSTEM_PARAMS: &[ParamSpec] = &[
    ParamSpec {
        name: "pulse-padding",
        type_str: "number",
        snippet: "pulse-padding={${1:2}}",
        doc: "Extra space rat the end of each pulse.",
    },
    ParamSpec {
        name: "marker-gap",
        type_str: "number",
        snippet: "marker-gap={${1:4}}",
        doc: "Spacing between markers.",
    },
    ParamSpec {
        name: "barline-stroke",
        type_str: "number",
        snippet: "barline-stroke={${1:1.2}}",
        doc: "Barline and accent thickness.",
    },
    ParamSpec {
        name: "brace-stroke",
        type_str: "number",
        snippet: "brace-stroke={${1:1.2}}",
        doc: "Brace thickness.",
    },
    ParamSpec {
        name: "voice-label",
        type_str: "\"never\" | \"once\" | \"always\"",
        snippet: "voice-label=${1:\"once\"}",
        doc: "Controls when voice labels are displayed.",
    },
    ParamSpec {
        name: "pickup",
        type_str: "\"strech\" | \"offset\"",
        snippet: "pickup={${1:\"offset\"}}",
        doc: "Pickup handling mode.",
    },
    ParamSpec {
        name: "layout",
        type_str: "\"classic\" | \"simplified\"",
        snippet: "layout=${1:\"classic\"}",
        doc: "Barline layout. Classic spans lyrics, simplified skips lyric lanes.",
    },
];

pub const STYLE_PARAMS: &[ParamSpec] = &[
    ParamSpec {
        name: "name",
        type_str: "string",
        snippet: "name=\"${1:title-text}\"",
        doc: "Name of the style. Use a built-in name or a custom one.",
    },
    ParamSpec {
        name: "font-family",
        type_str: "string",
        snippet: "font-family=\"${1:serif}\"",
        doc: "Font family.",
    },
    ParamSpec {
        name: "font-size",
        type_str: "number",
        snippet: "font-size={${1:24}}",
        doc: "Font size. Must be positive.",
    },
    ParamSpec {
        name: "font-style",
        type_str: "string",
        snippet: "font-style=\"${1:normal}\"",
        doc: "Font style: \"normal\" or \"italic\".",
    },
    ParamSpec {
        name: "font-stretch",
        type_str: "string",
        snippet: "font-stretch=\"${1:normal}\"",
        doc: "Font stretch, from \"ultra-condensed\" to \"ultra-expanded\".",
    },
    ParamSpec {
        name: "text-align",
        type_str: "\"left\" | \"center\" | \"right\"",
        snippet: "text-align=${1:\"left\"}",
        doc: "Text alignment inside row cells.",
    },
    ParamSpec {
        name: "font-weight",
        type_str: "string",
        snippet: "font-weight=\"${1:normal}\"",
        doc: "Font weight, from \"thin\" to \"black\".",
    },
    ParamSpec {
        name: "color",
        type_str: "string",
        snippet: "color=\"${1:#333333}\"",
        doc: "Text color.",
    },
    ParamSpec {
        name: "underline-stroke",
        type_str: "number",
        snippet: "underline-stroke={${1:2}}",
        doc: "Underline thickness.",
    },
    ParamSpec {
        name: "underline-gap",
        type_str: "number",
        snippet: "underline-gap={${1:4}}",
        doc: "Underline spacing.",
    },
    ParamSpec {
        name: "line-gap",
        type_str: "number",
        snippet: "line-gap={${1:4}}",
        doc: "Line spacing.",
    },
    ParamSpec {
        name: "margin",
        type_str: "number",
        snippet: "margin={${1:0}}",
        doc: "Margin on all sides.",
    },
    ParamSpec {
        name: "margin-top",
        type_str: "number",
        snippet: "margin-top={${1:0}}",
        doc: "Margin on the top side.",
    },
    ParamSpec {
        name: "margin-right",
        type_str: "number",
        snippet: "margin-right={${1:0}}",
        doc: "Margin on the right side.",
    },
    ParamSpec {
        name: "margin-bottom",
        type_str: "number",
        snippet: "margin-bottom={${1:0}}",
        doc: "Margin on the bottom side.",
    },
    ParamSpec {
        name: "margin-left",
        type_str: "number",
        snippet: "margin-left={${1:0}}",
        doc: "Margin on the left side.",
    },
    ParamSpec {
        name: "margin-x",
        type_str: "number",
        snippet: "margin-x={${1:0}}",
        doc: "Horizontal margin (left and right).",
    },
    ParamSpec {
        name: "margin-y",
        type_str: "number",
        snippet: "margin-y={${1:0}}",
        doc: "Vertical margin (top and bottom).",
    },
    ParamSpec {
        name: "padding",
        type_str: "number",
        snippet: "padding={${1:0}}",
        doc: "Padding on all sides.",
    },
    ParamSpec {
        name: "padding-top",
        type_str: "number",
        snippet: "padding-top={${1:0}}",
        doc: "Padding on the top side.",
    },
    ParamSpec {
        name: "padding-right",
        type_str: "number",
        snippet: "padding-right={${1:0}}",
        doc: "Padding on the right side.",
    },
    ParamSpec {
        name: "padding-bottom",
        type_str: "number",
        snippet: "padding-bottom={${1:0}}",
        doc: "Padding on the bottom side.",
    },
    ParamSpec {
        name: "padding-left",
        type_str: "number",
        snippet: "padding-left={${1:0}}",
        doc: "Padding on the left side.",
    },
    ParamSpec {
        name: "padding-x",
        type_str: "number",
        snippet: "padding-x={${1:0}}",
        doc: "Horizontal padding (left and right).",
    },
    ParamSpec {
        name: "padding-y",
        type_str: "number",
        snippet: "padding-y={${1:0}}",
        doc: "Vertical padding (top and bottom).",
    },
];

pub const ROW_PARAMS: &[ParamSpec] = &[
    ParamSpec {
        name: "left",
        type_str: "string | {string...}",
        snippet: "left=\"${1:Author}\"",
        doc: "Templates displayed in the left cell of the row.",
    },
    ParamSpec {
        name: "center",
        type_str: "string | {string...}",
        snippet: "center=\"${1:Title}\"",
        doc: "Templates displayed in the center cell of the row.",
    },
    ParamSpec {
        name: "right",
        type_str: "string | {string...}",
        snippet: "right=\"${1:Composer}\"",
        doc: "Templates displayed in the right cell of the row.",
    },
    ParamSpec {
        name: "left-style",
        type_str: "string | {string...}",
        snippet: "left-style=\"${1:header-text}\"",
        doc: "Styles used by the templates in the left cell, in order.",
    },
    ParamSpec {
        name: "center-style",
        type_str: "string | {string...}",
        snippet: "center-style=\"${1:header-text}\"",
        doc: "Styles used by the templates in the center cell, in order.",
    },
    ParamSpec {
        name: "right-style",
        type_str: "string | {string...}",
        snippet: "right-style=\"${1:header-text}\"",
        doc: "Styles used by the templates in the right cell, in order.",
    },
    ParamSpec {
        name: "style",
        type_str: "string",
        snippet: "style=\"${1:header-row}\"",
        doc: "Style used for the row's own spacing and border.",
    },
];

pub const TEMPO_PARAMS: &[ParamSpec] = &[
    ParamSpec {
        name: "value",
        type_str: "number",
        snippet: "value={${1:100}}",
        doc: "BPM value to label. Required.",
    },
    ParamSpec {
        name: "text",
        type_str: "string",
        snippet: "text=\"${1:Moderato.}\"",
        doc: "Text shown for this BPM. Required.",
    },
    ParamSpec {
        name: "style",
        type_str: "string",
        snippet: "style=\"${1:tempo-label}\"",
        doc: "Optional style name for the displayed tempo label.",
    },
];

pub const VERSES_PARAMS: &[ParamSpec] = &[ParamSpec {
    name: "include",
    type_str: "false | number | {number...}",
    snippet: "include={${1:1}}",
    doc: "Verse numbers to include in the output, or false for none.",
}];

pub const VOICE_PARAMS: &[ParamSpec] = &[
    ParamSpec {
        name: "include",
        type_str: "number | {number...}",
        snippet: "include={${1:1}}",
        doc: "Voice IDs to include in the output.",
    },
    ParamSpec {
        name: "names",
        type_str: "string | {string...}",
        snippet: "names=\"${1:value}\"",
        doc: "Aliases used for voice labels.",
    },
    ParamSpec {
        name: "lead",
        type_str: "integer",
        snippet: "lead={${1:1}}",
        doc: "Lead voice index used for lyric template fields.",
    },
];

pub const MIDI_PARAMS: &[ParamSpec] = &[
    ParamSpec {
        name: "staccato",
        type_str: "number",
        snippet: "staccato={${1:0.5}}",
        doc: "Staccato note length as a ratio of the note duration. (Default: 0.5)",
    },
    ParamSpec {
        name: "fermata",
        type_str: "number",
        snippet: "fermata={${1:0}}",
        doc: "Extra duration added to a fermata note as a ratio of its duration. (Default: 0)",
    },
    ParamSpec {
        name: "marcato",
        type_str: "number",
        snippet: "marcato={${1:20}}",
        doc: "Velocity added to marcato notes. (Default: 20)",
    },
    ParamSpec {
        name: "ppp",
        type_str: "number",
        snippet: "ppp={${1:16}}",
        doc: "MIDI velocity for ppp. (Default: 16)",
    },
    ParamSpec {
        name: "pp",
        type_str: "number",
        snippet: "pp={${1:32}}",
        doc: "MIDI velocity for pp. (Default: 32)",
    },
    ParamSpec {
        name: "p",
        type_str: "number",
        snippet: "p={${1:48}}",
        doc: "MIDI velocity for p. (Default: 48)",
    },
    ParamSpec {
        name: "mp",
        type_str: "number",
        snippet: "mp={${1:64}}",
        doc: "MIDI velocity for mp. (Default: 64)",
    },
    ParamSpec {
        name: "mf",
        type_str: "number",
        snippet: "mf={${1:80}}",
        doc: "MIDI velocity for mf. (Default: 80)",
    },
    ParamSpec {
        name: "f",
        type_str: "number",
        snippet: "f={${1:96}}",
        doc: "MIDI velocity for f. (Default: 96)",
    },
    ParamSpec {
        name: "ff",
        type_str: "number",
        snippet: "ff={${1:112}}",
        doc: "MIDI velocity for ff. (Default: 112)",
    },
    ParamSpec {
        name: "fff",
        type_str: "number",
        snippet: "fff={${1:127}}",
        doc: "MIDI velocity for fff. (Default: 127)",
    },
];

pub const KEY_PARAMS: &[ParamSpec] = &[
    ParamSpec {
        name: "prefix",
        type_str: "string",
        snippet: "value=${1:\"Do:\"}",
        doc: "Custom key prefix.",
    },
    ParamSpec {
        name: "label-style",
        type_str: "string",
        snippet: "style=\"${1:key-label}\"",
        doc: "Optional style name for the key change label.",
    },
];

pub const FONT_STYLE_VALUES: &[BuiltinValueSpec] = &[
    BuiltinValueSpec {
        label: "normal",
        detail: "Normal",
        doc: "Upright text.",
    },
    BuiltinValueSpec {
        label: "italic",
        detail: "Italic",
        doc: "Slanted text.",
    },
];

pub const TEXT_ALIGN_VALUES: &[BuiltinValueSpec] = &[
    BuiltinValueSpec {
        label: "left",
        detail: "Left",
        doc: "Align lines to the left edge of the text block.",
    },
    BuiltinValueSpec {
        label: "center",
        detail: "Center",
        doc: "Center lines inside the text block.",
    },
    BuiltinValueSpec {
        label: "right",
        detail: "Right",
        doc: "Align lines to the right edge of the text block.",
    },
];

pub const FONT_WEIGHT_VALUES: &[BuiltinValueSpec] = &[
    BuiltinValueSpec {
        label: "thin",
        detail: "Thin",
        doc: "Font weight 100.",
    },
    BuiltinValueSpec {
        label: "extra-light",
        detail: "Extra Light",
        doc: "Font weight 200.",
    },
    BuiltinValueSpec {
        label: "light",
        detail: "Light",
        doc: "Font weight 300.",
    },
    BuiltinValueSpec {
        label: "normal",
        detail: "Normal",
        doc: "Font weight 400.",
    },
    BuiltinValueSpec {
        label: "medium",
        detail: "Medium",
        doc: "Font weight 500.",
    },
    BuiltinValueSpec {
        label: "semibold",
        detail: "Semibold",
        doc: "Font weight 600.",
    },
    BuiltinValueSpec {
        label: "bold",
        detail: "Bold",
        doc: "Font weight 700.",
    },
    BuiltinValueSpec {
        label: "extra-bold",
        detail: "Extra Bold",
        doc: "Font weight 800.",
    },
    BuiltinValueSpec {
        label: "black",
        detail: "Black",
        doc: "Font weight 900.",
    },
];

pub const FONT_STRETCH_VALUES: &[BuiltinValueSpec] = &[
    BuiltinValueSpec {
        label: "ultra-condensed",
        detail: "Ultra Condensed",
        doc: "The most condensed font width.",
    },
    BuiltinValueSpec {
        label: "extra-condensed",
        detail: "Extra Condensed",
        doc: "A very condensed font width.",
    },
    BuiltinValueSpec {
        label: "condensed",
        detail: "Condensed",
        doc: "A condensed font width.",
    },
    BuiltinValueSpec {
        label: "semi-condensed",
        detail: "Semi Condensed",
        doc: "A slightly condensed font width.",
    },
    BuiltinValueSpec {
        label: "normal",
        detail: "Normal",
        doc: "The default font width.",
    },
    BuiltinValueSpec {
        label: "semi-expanded",
        detail: "Semi Expanded",
        doc: "A slightly expanded font width.",
    },
    BuiltinValueSpec {
        label: "expanded",
        detail: "Expanded",
        doc: "An expanded font width.",
    },
    BuiltinValueSpec {
        label: "extra-expanded",
        detail: "Extra Expanded",
        doc: "A very expanded font width.",
    },
    BuiltinValueSpec {
        label: "ultra-expanded",
        detail: "Ultra Expanded",
        doc: "The most expanded font width.",
    },
];

impl DirectiveKind {
    pub fn value_specs(&self, key: &str) -> Option<&'static [BuiltinValueSpec]> {
        match self {
            Self::Style => match key {
                "font-style" => Some(FONT_STYLE_VALUES),
                "font-weight" => Some(FONT_WEIGHT_VALUES),
                "font-stretch" => Some(FONT_STRETCH_VALUES),
                "text-align" => Some(TEXT_ALIGN_VALUES),
                _ => None,
            },
            _ => None,
        }
    }

    pub fn uses_style_name(&self, key: &str) -> bool {
        match self {
            Self::Style => key == "name",
            Self::Row => {
                matches!(key, "left-style" | "center-style" | "right-style" | "style")
            }
            _ => false,
        }
    }
}
