use core::{fmt, str::FromStr};

use crate::error::Error;

/// Decoded RGB status bitfield (byte 3, `RGBSTAT`).
///
/// The hardware retains the selected [`RgbEffect`] even when lighting is
/// disabled:
/// - Bit 7 (`0x80`): inverted power flag (`0` = enabled, `1` = disabled)
/// - Bits `6..=2` (`0x7C`): reserved; ignored on decode and cleared to `0` on encode
/// - Bits `1..=0` (`0x03`): active [`RgbEffect`]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct RgbState {
    /// Whether RGB lighting is enabled (`true`) or disabled (`false`).
    pub enabled: bool,
    /// Selected RGB lighting effect, preserved across power toggles.
    pub effect: RgbEffect,
}

impl RgbState {
    const BITS_POWER_OFF_MASK: u8 = 0x80; // 1000 0000
    const BITS_EFFECT_MASK: u8 = 0x03; // 0000 0011

    /// Decodes an [`RgbState`] from a raw `RGBSTAT` byte.
    ///
    /// Reserved bits `6..=2` (`0x7C`) are ignored so decoding never fails.
    #[must_use]
    pub const fn from_raw(byte: u8) -> Self {
        let enabled = (byte & Self::BITS_POWER_OFF_MASK) == 0;

        let Ok(effect) = RgbEffect::from_raw(byte & Self::BITS_EFFECT_MASK) else {
            unreachable!()
        };

        Self { enabled, effect }
    }

    /// Encodes this [`RgbState`] into a raw `RGBSTAT` byte with reserved bits cleared.
    #[must_use]
    pub const fn raw(self) -> u8 {
        let power_bit = if self.enabled {
            0x00
        } else {
            Self::BITS_POWER_OFF_MASK
        };

        power_bit | self.effect.raw()
    }
}

impl From<u8> for RgbState {
    fn from(byte: u8) -> Self {
        Self::from_raw(byte)
    }
}

impl From<RgbState> for u8 {
    fn from(state: RgbState) -> Self {
        state.raw()
    }
}

/// RGB lighting effect mode stored in bits `1..=0` of byte 3 (`RGBSTAT`).
///
/// [`FromStr`] matches effect names case-insensitively and ignores surrounding
/// whitespace.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum RgbEffect {
    /// Static single color (`0x00`). Uses [`crate::ColorPreset`].
    Solid = 0x00,
    /// Pulsing single color (`0x01`). Uses [`crate::ColorPreset`].
    Breathing = 0x01,
    /// Multi-color gradient transition (`0x02`). Ignores [`crate::ColorPreset`].
    Gradient = 0x02,
    /// Animated chasing multi-color pattern (`0x03`). Ignores [`crate::ColorPreset`].
    Chase = 0x03,
}

impl RgbEffect {
    /// Decodes an [`RgbEffect`] from its 2-bit raw value (`0x00..=0x03`).
    ///
    /// # Errors
    ///
    /// Returns [`Error::UnknownRgbEffectByte`] if `byte` is outside `0x00..=0x03`.
    pub const fn from_raw(byte: u8) -> Result<Self, Error> {
        match byte {
            0x00 => Ok(Self::Solid),
            0x01 => Ok(Self::Breathing),
            0x02 => Ok(Self::Gradient),
            0x03 => Ok(Self::Chase),
            _ => Err(Error::UnknownRgbEffectByte(byte)),
        }
    }

    /// Returns the raw 2-bit protocol value for this effect (`0x00..=0x03`).
    #[must_use]
    pub const fn raw(self) -> u8 {
        self as u8
    }
}

impl TryFrom<u8> for RgbEffect {
    type Error = Error;

    fn try_from(byte: u8) -> Result<Self, Self::Error> {
        Self::from_raw(byte)
    }
}

impl From<RgbEffect> for u8 {
    fn from(effect: RgbEffect) -> Self {
        effect.raw()
    }
}

impl FromStr for RgbEffect {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim() {
            s if s.eq_ignore_ascii_case("solid") => Ok(Self::Solid),
            s if s.eq_ignore_ascii_case("breathing") => Ok(Self::Breathing),
            s if s.eq_ignore_ascii_case("gradient") => Ok(Self::Gradient),
            s if s.eq_ignore_ascii_case("chase") => Ok(Self::Chase),
            _ => Err(Error::UnknownRgbEffectName),
        }
    }
}

impl fmt::Display for RgbEffect {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self {
            Self::Solid => "solid",
            Self::Breathing => "breathing",
            Self::Gradient => "gradient",
            Self::Chase => "chase",
        };

        f.write_str(name)
    }
}
