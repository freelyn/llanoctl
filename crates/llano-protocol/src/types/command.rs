use crate::error::Error;

/// Host-to-device command byte (byte 0 of an outgoing [`crate::Frame`]).
///
/// The optional state-query command (`0x80`) is constructed via [`crate::query`]
/// rather than being a variant of this enum.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Command {
    /// Applies updated settings without claiming host control (`0x00`).
    ///
    /// In [`crate::ControlMode::Host`], applies all fields. In
    /// [`crate::ControlMode::Manual`], applies only lighting and power changes
    /// while the firmware ignores [`crate::FanPercent`] and stays in manual mode.
    Update = 0x00,
    /// Switches from [`crate::ControlMode::Manual`] to [`crate::ControlMode::Host`]
    /// and applies all settings, including [`crate::FanPercent`] (`0x01`).
    SetHostControl = 0x01,
}

impl Command {
    /// Decodes a [`Command`] from its raw wire byte.
    ///
    /// # Errors
    ///
    /// Returns [`Error::UnknownCommandByte`] if `byte` is neither `0x00` nor `0x01`.
    pub const fn from_raw(byte: u8) -> Result<Self, Error> {
        match byte {
            0x00 => Ok(Self::Update),
            0x01 => Ok(Self::SetHostControl),
            _ => Err(Error::UnknownCommandByte(byte)),
        }
    }

    /// Returns the raw protocol byte for this command.
    #[must_use]
    pub const fn raw(self) -> u8 {
        self as u8
    }
}

impl TryFrom<u8> for Command {
    type Error = Error;

    fn try_from(byte: u8) -> Result<Self, Self::Error> {
        Self::from_raw(byte)
    }
}

impl From<Command> for u8 {
    fn from(command: Command) -> Self {
        command.raw()
    }
}
