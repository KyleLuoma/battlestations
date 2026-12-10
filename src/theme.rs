use std::collections::HashMap;

use ratatui::style::{Color, Style};
use serde::{Deserialize, Deserializer, Serialize, Serializer, de::Error};

use crate::domain::SectionKind;

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Theme {
    pub schema_version: u32,
    #[serde(default)]
    pub ui: UiStyles,
    #[serde(default)]
    pub sections: HashMap<SectionKind, SectionStyles>,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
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

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct SectionStyles {
    pub title: ColorStyle,
    pub content: ColorStyle,
    pub events: ColorStyle,
}

#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize)]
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

impl Serialize for ThemeColor {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        match self.0 {
            Color::Black => serializer.serialize_str("black"),
            Color::Red => serializer.serialize_str("red"),
            Color::Green => serializer.serialize_str("green"),
            Color::Yellow => serializer.serialize_str("yellow"),
            Color::Blue => serializer.serialize_str("blue"),
            Color::Magenta => serializer.serialize_str("magenta"),
            Color::Cyan => serializer.serialize_str("cyan"),
            Color::Gray => serializer.serialize_str("gray"),
            Color::DarkGray => serializer.serialize_str("dark_gray"),
            Color::LightRed => serializer.serialize_str("light_red"),
            Color::LightGreen => serializer.serialize_str("light_green"),
            Color::LightYellow => serializer.serialize_str("light_yellow"),
            Color::LightBlue => serializer.serialize_str("light_blue"),
            Color::LightMagenta => serializer.serialize_str("light_magenta"),
            Color::LightCyan => serializer.serialize_str("light_cyan"),
            Color::White => serializer.serialize_str("white"),
            Color::Rgb(r, g, b) => serializer.serialize_str(&format!("#{r:02x}{g:02x}{b:02x}")),
            _ => serializer.serialize_str("reset"),
        }
    }
}
