//! Parsing human-readable CLI values into domain types and encoding a frame.

use core::str::FromStr;

use llano_protocol::{
    AnimationSpeed, Brightness, ColorPreset, Command, DeviceSettings, Error, FanPercent,
    PowerState, RgbEffect, RgbState, encode,
};

fn main() -> Result<(), Error> {
    // Parse string inputs case-insensitively (e.g., from CLI flags or a config file).
    let power = PowerState::from_str("ON")?;
    let effect = RgbEffect::from_str("breathing")?;
    let color_preset = ColorPreset::from_str("purple")?; // alias for Lilac
    let animation_speed = AnimationSpeed::from_str("fast")?;

    // Strict validation rejects out-of-range fan speeds (> 100%).
    let invalid_fan = FanPercent::new(120);
    assert_eq!(invalid_fan, Err(Error::InvalidFanPercent(120)));
    println!("Rejected invalid fan speed: {}", invalid_fan.unwrap_err());

    // Or clamp safely to 100% when saturation is preferred.
    let clamped_fan = FanPercent::clamped(120);
    assert_eq!(clamped_fan, FanPercent::MAX);

    let settings = DeviceSettings {
        fan_percent: FanPercent::new(50)?,
        power,
        rgb: RgbState {
            enabled: true,
            effect,
        },
        color_preset,
        animation_speed,
        brightness: Brightness::new(128),
    };

    let frame = encode(Command::Update, settings);
    assert_eq!(
        frame.to_bytes(),
        [0x00, 0x32, 0x00, 0x01, 0x03, 0x01, 0x80, 0x48]
    );

    println!(
        "Canonical values: fan={}% (~{} RPM), power={}, effect={}, color={}, speed={}, brightness={}",
        settings.fan_percent,
        settings.fan_percent.estimated_rpm(),
        settings.power,
        settings.rgb.effect,
        settings.color_preset,
        settings.animation_speed,
        settings.brightness,
    );
    println!("Encoded 8-byte frame: {:02X?}", frame.to_bytes());

    Ok(())
}
