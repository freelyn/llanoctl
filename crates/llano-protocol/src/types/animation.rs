use core::{fmt, str::FromStr};

use crate::error::Error;

/// RGB animation speed preset (byte 5).
///
/// The wire encoding uses an inverted scale where `0x00` is the fastest speed
/// and `0x03` is the slowest. Strict validation of `0x00..=0x03` prevents
/// sending invalid bytes that can freeze or turn off the LED controller.
///
/// [`FromStr`] matches speed names case-insensitively and ignores surrounding
/// whitespace.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum AnimationSpeed {
    /// Fastest animation speed (`0x00`).
    Fastest = 0x00,
    /// Fast animation speed (`0x01`).
    Fast = 0x01,
    /// Slow animation speed (`0x02`).
    Slow = 0x02,
    /// Slowest animation speed (`0x03`).
    Slowest = 0x03,
}

impl AnimationSpeed {
    /// Decodes an [`AnimationSpeed`] from its raw wire byte (`0x00..=0x03`).
    ///
    /// # Errors
    ///
    /// Returns [`Error::UnknownAnimationSpeedByte`] if `byte` is outside `0x00..=0x03`.
    pub const fn from_raw(byte: u8) -> Result<Self, Error> {
        match byte {
            0x00 => Ok(Self::Fastest),
            0x01 => Ok(Self::Fast),
            0x02 => Ok(Self::Slow),
            0x03 => Ok(Self::Slowest),
            _ => Err(Error::UnknownAnimationSpeedByte(byte)),
        }
    }

    /// Returns the raw protocol byte for this animation speed.
    #[must_use]
    pub const fn raw(self) -> u8 {
        self as u8
    }
}

impl TryFrom<u8> for AnimationSpeed {
    type Error = Error;

    fn try_from(byte: u8) -> Result<Self, Self::Error> {
        Self::from_raw(byte)
    }
}

impl From<AnimationSpeed> for u8 {
    fn from(speed: AnimationSpeed) -> Self {
        speed.raw()
    }
}

impl FromStr for AnimationSpeed {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim() {
            s if s.eq_ignore_ascii_case("fastest") => Ok(Self::Fastest),
            s if s.eq_ignore_ascii_case("fast") => Ok(Self::Fast),
            s if s.eq_ignore_ascii_case("slow") => Ok(Self::Slow),
            s if s.eq_ignore_ascii_case("slowest") => Ok(Self::Slowest),
            _ => Err(Error::UnknownAnimationSpeedName),
        }
    }
}

impl fmt::Display for AnimationSpeed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self {
            Self::Fastest => "fastest",
            Self::Fast => "fast",
            Self::Slow => "slow",
            Self::Slowest => "slowest",
        };

        f.write_str(name)
    }
}
