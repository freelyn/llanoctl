use core::{fmt, str::FromStr};

use crate::error::Error;

/// Overall device power state (byte 2).
///
/// The wire encoding is inverted relative to typical boolean flags: `0x00`
/// means powered on and `0x01` means powered off. When powered off, the fan
/// stops completely and both the display and RGB lighting turn off, while all
/// other settings are retained in controller registers and restored upon
/// powering back on.
///
/// [`FromStr`] matches `"on"` and `"off"` case-insensitively and ignores
/// surrounding whitespace.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum PowerState {
    /// Device is powered on: fan, display, and RGB lighting are active (`0x00`).
    On = 0x00,
    /// Device is powered off: fan is stopped, display and RGB lighting are off (`0x01`).
    Off = 0x01,
}

impl PowerState {
    /// Decodes a [`PowerState`] from its raw wire byte.
    ///
    /// # Errors
    ///
    /// Returns [`Error::UnknownPowerStateByte`] if `byte` is neither `0x00` nor `0x01`.
    pub const fn from_raw(byte: u8) -> Result<Self, Error> {
        match byte {
            0x00 => Ok(Self::On),
            0x01 => Ok(Self::Off),
            _ => Err(Error::UnknownPowerStateByte(byte)),
        }
    }

    /// Returns the raw protocol byte for this power state.
    #[must_use]
    pub const fn raw(self) -> u8 {
        self as u8
    }
}

impl TryFrom<u8> for PowerState {
    type Error = Error;

    fn try_from(byte: u8) -> Result<Self, Self::Error> {
        Self::from_raw(byte)
    }
}

impl From<PowerState> for u8 {
    fn from(state: PowerState) -> Self {
        state.raw()
    }
}

impl FromStr for PowerState {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim() {
            s if s.eq_ignore_ascii_case("on") => Ok(Self::On),
            s if s.eq_ignore_ascii_case("off") => Ok(Self::Off),
            _ => Err(Error::UnknownPowerStateName),
        }
    }
}

impl fmt::Display for PowerState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self {
            Self::On => "on",
            Self::Off => "off",
        };

        f.write_str(name)
    }
}
