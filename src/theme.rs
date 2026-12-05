use std::collections::HashMap;

use ratatui::style::{Color, Style};
use serde::{Deserialize, Deserializer, de::Error};

use crate::domain::SectionKind;

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Theme {
    pub schema_version: u32,
    #[serde(default)]
    pub ui: UiStyles,
    #[serde(default)]
    pub sections: HashMap<SectionKind, SectionStyles>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct UiStyles {
    pub background: ColorStyle,
    pub border: ColorStyle,
    pub header: ColorStyle,
    pub panel_title: ColorStyle,
    pub set_item: ColorStyle,
    pub selected: ColorStyle,
    pub card_title: ColorStyle,
    pub section_title: ColorStyle,
    pub section_content: ColorStyle,
    pub footer: ColorStyle,
    pub warning: ColorStyle,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct SectionStyles {
    pub title: ColorStyle,
    pub content: ColorStyle,
}

#[derive(Clone, Copy, Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ColorStyle {
    pub foreground: Option<ThemeColor>,
    pub background: Option<ThemeColor>,
}

impl ColorStyle {
    pub fn style(self) -> Style {
        let mut style = Style::default();
        if let Some(color) = self.foreground {
            style = style.fg(color.0);
        }
        if let Some(color) = self.background {
            style = style.bg(color.0);
        }
        style
    }
}

#[derive(Clone, Copy, Debug)]
pub struct ThemeColor(Color);

impl<'de> Deserialize<'de> for ThemeColor {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        let named = match value.as_str() {
            "black" => Some(Color::Black),
            "red" => Some(Color::Red),
            "green" => Some(Color::Green),
            "yellow" => Some(Color::Yellow),
            "blue" => Some(Color::Blue),
            "magenta" => Some(Color::Magenta),
            "cyan" => Some(Color::Cyan),
            "gray" => Some(Color::Gray),
            "dark_gray" => Some(Color::DarkGray),
            "light_red" => Some(Color::LightRed),
            "light_green" => Some(Color::LightGreen),
            "light_yellow" => Some(Color::LightYellow),
            "light_blue" => Some(Color::LightBlue),
            "light_magenta" => Some(Color::LightMagenta),
            "light_cyan" => Some(Color::LightCyan),
            "white" => Some(Color::White),
            _ => None,
        };
        if let Some(color) = named {
            return Ok(Self(color));
        }
        if let Some(hex) = value.strip_prefix('#')
            && hex.len() == 6
            && hex.bytes().all(|c| c.is_ascii_hexdigit())
        {
            let rgb = u32::from_str_radix(hex, 16).map_err(D::Error::custom)?;
            return Ok(Self(Color::Rgb(
                (rgb >> 16) as u8,
                (rgb >> 8) as u8,
                rgb as u8,
            )));
        }
        Err(D::Error::custom(format!(
            "invalid color {value:?}; use a supported name or #RRGGBB"
        )))
    }
}
