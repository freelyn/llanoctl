use core::fmt;

use crate::error::Error;

/// Validated fan speed percentage in the safe `0..=100` range (byte 1).
///
/// The controller firmware does not clamp values above `100` (`0x64`), so
/// out-of-range bytes are rejected to prevent driving the fan past its rated
/// `2800` RPM maximum.
///
/// Note that `0%` ([`Self::MIN`]) does **not** stop the fan—the controller
/// maintains a hardware baseline of `300` RPM while powered on. Use
/// [`crate::PowerState::Off`] to stop the fan completely.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(transparent)]
pub struct FanPercent(u8);

impl FanPercent {
    /// Minimum fan speed (`0%`, hardware baseline `300` RPM; does not stop the fan).
    pub const MIN: Self = Self(0);

    /// Maximum rated fan speed (`100%`, approximately `2800` RPM).
    pub const MAX: Self = Self(100);

    /// Creates a [`FanPercent`] after verifying that `percent <= 100`.
    ///
    /// # Errors
    ///
    /// Returns [`Error::InvalidFanPercent`] if `percent` exceeds `100`.
    pub const fn new(percent: u8) -> Result<Self, Error> {
        if percent <= Self::MAX.0 {
            Ok(Self(percent))
        } else {
            Err(Error::InvalidFanPercent(percent))
        }
    }

    /// Creates a [`FanPercent`], saturating values greater than `100` to [`Self::MAX`].
    #[must_use]
    pub const fn clamped(percent: u8) -> Self {
        if percent > Self::MAX.0 {
            Self::MAX
        } else {
            Self(percent)
        }
    }

    /// Returns the raw percentage byte (`0..=100`).
    #[must_use]
    pub const fn raw(self) -> u8 {
        self.0
    }

    /// Estimates the fan speed in RPM using the device's linear approximation.
    ///
    /// Returns `300` RPM for `0..=1%`, and `300 + 25 * percent` RPM for
    /// `2..=100%` (up to `2800` RPM at `100%`).
    #[must_use]
    pub const fn estimated_rpm(self) -> u16 {
        if self.0 <= 1 {
            300
        } else {
            300 + 25 * (self.0 as u16)
        }
    }
}

impl TryFrom<u8> for FanPercent {
    type Error = Error;

    fn try_from(byte: u8) -> Result<Self, Self::Error> {
        Self::new(byte)
    }
}

impl From<FanPercent> for u8 {
    fn from(percent: FanPercent) -> Self {
        percent.raw()
    }
}

impl fmt::Display for FanPercent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}
