//! A module containing things that multiple parts of the compiler use

pub mod role;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PredefinedComponent {
    /// A type
    Type,
    /// An identifier
    Identifier,
    /// A concrete value
    Value,
    /// A statement
    ///
    /// eg. if statement, variable declaration, ...
    Statement,
}

/// The different types a variable can have
/// TODO: Add advanced types likes structs and such
#[derive(Debug, PartialEq, Clone, Copy)]
pub enum TypedValue {
    Char(char),
    Bool(bool),
    Int(u64),
    Float(f64),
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
