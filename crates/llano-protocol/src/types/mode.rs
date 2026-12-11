use core::fmt;

use crate::error::Error;

/// Control arbitration mode reported by the device (byte 0 of a response [`crate::Frame`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum ControlMode {
    /// Device is controlled by the host over USB HID (`0x80`).
    ///
    /// Both [`crate::Command::Update`] and [`crate::Command::SetHostControl`]
    /// apply all settings.
    Host = 0x80,
    /// Device is in manual control mode after local physical interaction (`0x88`).
    ///
    /// In this mode, the firmware ignores [`crate::FanPercent`] changes sent
    /// with [`crate::Command::Update`] (while still applying lighting and power
    /// changes) until host control is reclaimed with [`crate::Command::SetHostControl`].
    Manual = 0x88,
}

impl ControlMode {
    /// Decodes a [`ControlMode`] from its raw wire byte.
    ///
    /// # Errors
    ///
    /// Returns [`Error::UnknownControlModeByte`] if `byte` is neither `0x80` nor `0x88`.
    pub const fn from_raw(byte: u8) -> Result<Self, Error> {
        match byte {
            0x80 => Ok(Self::Host),
            0x88 => Ok(Self::Manual),
            _ => Err(Error::UnknownControlModeByte(byte)),
        }
    }

    /// Returns the raw protocol byte for this control mode.
    #[must_use]
    pub const fn raw(self) -> u8 {
        self as u8
    }
}

impl TryFrom<u8> for ControlMode {
    type Error = Error;

    fn try_from(byte: u8) -> Result<Self, Self::Error> {
        Self::from_raw(byte)
    }
}

impl From<ControlMode> for u8 {
    fn from(mode: ControlMode) -> Self {
        mode.raw()
    }
}

impl fmt::Display for ControlMode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self {
            Self::Host => "host",
            Self::Manual => "manual",
        };

        f.write_str(name)
    }
}
