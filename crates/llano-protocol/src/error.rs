use thiserror::Error;

/// Errors returned when decoding protocol frames, validating raw field bytes,
/// or parsing string names.
#[derive(Debug, Error, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Error {
    /// Byte 0 in a host frame did not match a known [`crate::Command`].
    #[error("unknown command byte: {0:#04X}")]
    UnknownCommandByte(u8),

    /// Byte 0 in a device response frame did not match a known [`crate::ControlMode`].
    #[error("unknown control mode byte: {0:#04X}")]
    UnknownControlModeByte(u8),

    /// Fan speed percentage byte exceeded the safe `0..=100` range.
    #[error("invalid fan speed percentage: {0} ({0:#04X}, expected 0..=100)")]
    InvalidFanPercent(u8),

    /// Byte 2 did not match a known [`crate::PowerState`].
    #[error("unknown power state byte: {0:#04X}")]
    UnknownPowerStateByte(u8),

    /// String could not be parsed as a [`crate::PowerState`].
    #[error("unknown power state name (expected: on, off)")]
    UnknownPowerStateName,

    /// Raw byte did not match a known [`crate::RgbEffect`] (`0x00..=0x03`).
    #[error("unknown rgb effect byte: {0:#04X}")]
    UnknownRgbEffectByte(u8),

    /// String could not be parsed as an [`crate::RgbEffect`].
    #[error("unknown rgb effect name (expected: solid, breathing, gradient, chase)")]
    UnknownRgbEffectName,

    /// Byte 4 did not match a known [`crate::ColorPreset`].
    #[error("unknown color preset byte: {0:#04X}")]
    UnknownColorPresetByte(u8),

    /// String could not be parsed as a [`crate::ColorPreset`].
    #[error("unknown color preset name (expected: red, blue, green, lilac, purple, orange)")]
    UnknownColorPresetName,

    /// Byte 5 did not match a known [`crate::AnimationSpeed`].
    #[error("unknown animation speed byte: {0:#04X}")]
    UnknownAnimationSpeedByte(u8),

    /// String could not be parsed as an [`crate::AnimationSpeed`].
    #[error("unknown animation speed name (expected: fastest, fast, slow, slowest)")]
    UnknownAnimationSpeedName,

    /// Byte 7 of an 8-byte packet did not match the one's-complement checksum of bytes `0..=6`.
    #[error("invalid frame checksum: expected {expected:#04X}, got {got:#04X}")]
    InvalidFrameChecksum {
        /// Checksum computed from payload bytes `0..=6`.
        expected: u8,
        /// Checksum byte received in byte 7.
        got: u8,
    },
}
