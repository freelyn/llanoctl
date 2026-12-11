use crate::{
    AnimationSpeed, Brightness, ColorPreset, Command, ControlMode, DeviceSettings, DeviceState,
    Error, FanPercent, Frame, PowerState, RgbState,
};

const QUERY_COMMAND_BYTE: u8 = 0x80;

/// Encodes a host [`Command`] and target [`DeviceSettings`] into a checksummed [`Frame`].
///
/// The returned frame is ready to be sent to the device via a HID Feature Report
/// (`SET_REPORT`), after prepending the transport layer's `Report ID = 0x00` byte.
#[must_use]
pub const fn encode(command: Command, settings: DeviceSettings) -> Frame {
    Frame::from_payload([
        command.raw(),                  // Byte 0: CMD
        settings.fan_percent.raw(),     // Byte 1: FAN
        settings.power.raw(),           // Byte 2: PWR
        settings.rgb.raw(),             // Byte 3: RGBSTAT
        settings.color_preset.raw(),    // Byte 4: COLOR_PRESET
        settings.animation_speed.raw(), // Byte 5: ANIM_SPEED
        settings.brightness.raw(),      // Byte 6: BRIGHTNESS
    ])
}

/// Decodes a validated [`Frame`] received from the device into a [`DeviceState`].
///
/// The frame's checksum is guaranteed to be valid by [`Frame`]. This function
/// validates each protocol field byte in bytes `0..=6`.
///
/// # Errors
///
/// Returns an [`Error`] if any protocol field contains an unrecognized or
/// out-of-range byte value:
/// - [`Error::UnknownControlModeByte`] for byte 0
/// - [`Error::InvalidFanPercent`] for byte 1
/// - [`Error::UnknownPowerStateByte`] for byte 2
/// - [`Error::UnknownColorPresetByte`] for byte 4
/// - [`Error::UnknownAnimationSpeedByte`] for byte 5
pub fn decode(frame: Frame) -> Result<DeviceState, Error> {
    let [
        control_mode,    // Byte 0: MODE
        fan_percent,     // Byte 1: FAN
        power,           // Byte 2: PWR
        rgb,             // Byte 3: RGBSTAT
        color_preset,    // Byte 4: COLOR_PRESET
        animation_speed, // Byte 5: ANIM_SPEED
        brightness,      // Byte 6: BRIGHTNESS
    ] = frame.payload();

    Ok(DeviceState {
        control_mode: ControlMode::from_raw(control_mode)?,
        settings: DeviceSettings {
            fan_percent: FanPercent::new(fan_percent)?,
            power: PowerState::from_raw(power)?,
            rgb: RgbState::from_raw(rgb),
            color_preset: ColorPreset::from_raw(color_preset)?,
            animation_speed: AnimationSpeed::from_raw(animation_speed)?,
            brightness: Brightness::new(brightness),
        },
    })
}

/// Builds the optional state-query [`Frame`] (`[0x80, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x7F]`).
///
/// The device returns its current register state on a direct HID `GET_REPORT`
/// without requiring this packet first. Sending it via `SET_REPORT` before
/// reading is optional and mirrors the official vendor software's polling loop.
#[must_use]
pub const fn query() -> Frame {
    Frame::from_payload([QUERY_COMMAND_BYTE, 0, 0, 0, 0, 0, 0])
}
