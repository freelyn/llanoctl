use crate::types::{
    AnimationSpeed, Brightness, ColorPreset, ControlMode, FanPercent, PowerState, RgbState,
};

/// Mutable device configuration corresponding to protocol payload bytes `1..=6`.
///
/// Because the protocol has no partial-update commands, every outgoing
/// `SET_REPORT` frame transmits a complete [`DeviceSettings`] snapshot.
/// Typical updates follow a Read-Modify-Write cycle using [`crate::decode`]
/// and [`crate::encode`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct DeviceSettings {
    /// Target fan speed percentage (`0..=100`, byte 1).
    pub fan_percent: FanPercent,
    /// Overall device power state (`on` or `off`, byte 2).
    pub power: PowerState,
    /// RGB lighting power flag and active effect mode (byte 3).
    pub rgb: RgbState,
    /// Active RGB color preset for single-color effects (byte 4).
    pub color_preset: ColorPreset,
    /// RGB animation speed preset (byte 5).
    pub animation_speed: AnimationSpeed,
    /// RGB LED brightness level (`0..=255`, byte 6).
    pub brightness: Brightness,
}

/// Complete device state decoded from a device response [`crate::Frame`].
///
/// Combines the current control arbitration mode reported in byte 0 with the
/// active [`DeviceSettings`] from bytes `1..=6`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct DeviceState {
    /// Current control ownership reported by the firmware (byte 0).
    pub control_mode: ControlMode,
    /// Active cooling, power, and lighting settings (bytes `1..=6`).
    pub settings: DeviceSettings,
}
