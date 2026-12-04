//! A module containing things that multiple parts of the compiler use

use std::fmt::Display;

pub mod role;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PredefinedComponent {
    Type,
    Identifier,
    Value,
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum FundamentalType {
    Char,
    Bool,
    Int,
    Float,
}

impl Display for FundamentalType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let stringified = match self {
            Self::Int => "#int",
            Self::Float => "#float",
            Self::Char => "#char",
            Self::Bool => "#bool",
        };
        f.write_str(stringified)
    }
}

/// Possible actions that can be used when setting terminal colors
pub enum ColorAction {
    ForeGroundRGB(u8, u8, u8),
    BackGroundRGB(u8, u8, u8),
    Reset,
}

/// Returns a text color escape sequence
pub fn set_text_color(color: ColorAction) -> String {
    match color {
        ColorAction::ForeGroundRGB(r, g, b) => format!("\x1b[38;2;{r};{g};{b}m"),
        ColorAction::BackGroundRGB(r, g, b) => format!("\x1b[48;2;{r};{g};{b}m"),
        ColorAction::Reset => String::from("\x1b[m"),
    }
}
