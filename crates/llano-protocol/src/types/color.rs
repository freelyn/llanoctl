use core::{fmt, str::FromStr};

use crate::error::Error;

/// Static RGB color preset (byte 4).
///
/// This setting applies only to single-color effects ([`crate::RgbEffect::Solid`]
/// and [`crate::RgbEffect::Breathing`]); the firmware ignores it when
/// [`crate::RgbEffect::Gradient`] or [`crate::RgbEffect::Chase`] is active.
///
/// [`FromStr`] matches preset names case-insensitively and accepts `"purple"`
/// as an alias for [`ColorPreset::Lilac`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum ColorPreset {
    /// Red (`0x00`).
    Red = 0x00,
    /// Blue (`0x01`).
    Blue = 0x01,
    /// Green (`0x02`).
    Green = 0x02,
    /// Lilac / purple (`0x03`).
    Lilac = 0x03,
    /// Orange (`0x04`).
    Orange = 0x04,
}

impl ColorPreset {
    /// Decodes a [`ColorPreset`] from its raw wire byte (`0x00..=0x04`).
    ///
    /// # Errors
    ///
    /// Returns [`Error::UnknownColorPresetByte`] if `byte` is outside `0x00..=0x04`.
    pub const fn from_raw(byte: u8) -> Result<Self, Error> {
        match byte {
            0x00 => Ok(Self::Red),
            0x01 => Ok(Self::Blue),
            0x02 => Ok(Self::Green),
            0x03 => Ok(Self::Lilac),
            0x04 => Ok(Self::Orange),
            _ => Err(Error::UnknownColorPresetByte(byte)),
        }
    }

    /// Returns the raw protocol byte for this color preset.
    #[must_use]
    pub const fn raw(self) -> u8 {
        self as u8
    }
}

impl TryFrom<u8> for ColorPreset {
    type Error = Error;

    fn try_from(byte: u8) -> Result<Self, Self::Error> {
        Self::from_raw(byte)
    }
}

impl From<ColorPreset> for u8 {
    fn from(preset: ColorPreset) -> Self {
        preset.raw()
    }
}

impl FromStr for ColorPreset {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim() {
            s if s.eq_ignore_ascii_case("red") => Ok(Self::Red),
            s if s.eq_ignore_ascii_case("blue") => Ok(Self::Blue),
            s if s.eq_ignore_ascii_case("green") => Ok(Self::Green),
            s if s.eq_ignore_ascii_case("lilac") => Ok(Self::Lilac),
            s if s.eq_ignore_ascii_case("purple") => Ok(Self::Lilac),
            s if s.eq_ignore_ascii_case("orange") => Ok(Self::Orange),
            _ => Err(Error::UnknownColorPresetName),
        }
    }
}

impl fmt::Display for ColorPreset {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self {
            Self::Red => "red",
            Self::Blue => "blue",
            Self::Green => "green",
            Self::Lilac => "lilac",
            Self::Orange => "orange",
        };

        f.write_str(name)
    }
}
