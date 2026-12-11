use core::fmt;

/// RGB LED brightness level covering the full `0x00..=0xFF` hardware range (byte 6).
///
/// Unlike the official vendor software (which restricts its slider to a minimum
/// of `20` / `0x14`), this type exposes the full hardware range and operates
/// independently of [`crate::RgbState::enabled`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(transparent)]
pub struct Brightness(u8);

impl Brightness {
    /// Minimum hardware brightness (`0`).
    pub const MIN: Self = Self(0x00);

    /// Maximum hardware brightness (`255`).
    pub const MAX: Self = Self(0xFF);

    /// Creates a [`Brightness`] from any raw `u8` level (`0..=255`).
    #[must_use]
    pub const fn new(level: u8) -> Self {
        Self(level)
    }

    /// Returns the raw brightness byte (`0x00..=0xFF`).
    #[must_use]
    pub const fn raw(self) -> u8 {
        self.0
    }
}

impl From<u8> for Brightness {
    fn from(byte: u8) -> Self {
        Self::new(byte)
    }
}

impl From<Brightness> for u8 {
    fn from(brightness: Brightness) -> Self {
        brightness.raw()
    }
}

impl fmt::Display for Brightness {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}
