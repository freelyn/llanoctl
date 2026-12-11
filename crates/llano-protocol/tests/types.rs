#![allow(missing_docs)]

use core::str::FromStr;

use llano_protocol::{
    AnimationSpeed, Brightness, ColorPreset, Command, ControlMode, Error, FanPercent, PowerState,
    RgbEffect, RgbState,
};

#[test]
fn command_exhaustive_bytes() {
    for byte in 0u8..=u8::MAX {
        let res = Command::from_raw(byte);
        assert_eq!(Command::try_from(byte), res);

        match byte {
            0x00 => {
                assert_eq!(res, Ok(Command::Update));
                assert_eq!(u8::from(res.unwrap()), byte);
            }
            0x01 => {
                assert_eq!(res, Ok(Command::SetHostControl));
                assert_eq!(u8::from(res.unwrap()), byte);
            }
            _ => assert_eq!(res, Err(Error::UnknownCommandByte(byte))),
        }
    }
}

#[test]
fn control_mode_exhaustive_bytes_and_display() {
    for byte in 0u8..=u8::MAX {
        let res = ControlMode::from_raw(byte);
        assert_eq!(ControlMode::try_from(byte), res);

        match byte {
            0x80 => {
                let mode = res.unwrap();
                assert_eq!(mode, ControlMode::Host);
                assert_eq!(u8::from(mode), byte);
                assert_eq!(mode.to_string(), "host");
            }
            0x88 => {
                let mode = res.unwrap();
                assert_eq!(mode, ControlMode::Manual);
                assert_eq!(u8::from(mode), byte);
                assert_eq!(mode.to_string(), "manual");
            }
            _ => assert_eq!(res, Err(Error::UnknownControlModeByte(byte))),
        }
    }
}

#[test]
fn fan_percent_exhaustive_bounds_clamped_rpm_and_display() {
    for byte in 0u8..=u8::MAX {
        let res = FanPercent::new(byte);
        assert_eq!(FanPercent::try_from(byte), res);

        if byte <= 100 {
            let fan = res.unwrap();
            assert_eq!(fan.raw(), byte);
            assert_eq!(u8::from(fan), byte);
            assert_eq!(FanPercent::clamped(byte), fan);
            assert_eq!(fan.to_string(), byte.to_string());
        } else {
            assert_eq!(res, Err(Error::InvalidFanPercent(byte)));
            assert_eq!(FanPercent::clamped(byte), FanPercent::MAX);
        }
    }

    assert_eq!(FanPercent::MIN.raw(), 0);
    assert_eq!(FanPercent::MAX.raw(), 100);
    assert!(FanPercent::MIN < FanPercent::MAX);

    assert_eq!(FanPercent::new(0).unwrap().estimated_rpm(), 300);
    assert_eq!(FanPercent::new(1).unwrap().estimated_rpm(), 300);
    assert_eq!(FanPercent::new(2).unwrap().estimated_rpm(), 350);
    assert_eq!(FanPercent::new(50).unwrap().estimated_rpm(), 1550);
    assert_eq!(FanPercent::new(100).unwrap().estimated_rpm(), 2800);

    // Делегирование Display сохраняет флаги ширины и выравнивания
    assert_eq!(format!("{:>3}", FanPercent::new(5).unwrap()), "  5");
    assert_eq!(format!("{:03}", FanPercent::new(5).unwrap()), "005");
}

#[test]
fn power_state_exhaustive_bytes_display_and_from_str() {
    for byte in 0u8..=u8::MAX {
        let res = PowerState::from_raw(byte);
        assert_eq!(PowerState::try_from(byte), res);

        match byte {
            0x00 => {
                assert_eq!(res, Ok(PowerState::On));
                assert_eq!(u8::from(res.unwrap()), byte);
            }
            0x01 => {
                assert_eq!(res, Ok(PowerState::Off));
                assert_eq!(u8::from(res.unwrap()), byte);
            }
            _ => assert_eq!(res, Err(Error::UnknownPowerStateByte(byte))),
        }
    }

    for state in [PowerState::On, PowerState::Off] {
        assert_eq!(PowerState::from_str(&state.to_string()), Ok(state));
    }

    assert_eq!(PowerState::from_str("  ON \n"), Ok(PowerState::On));
    assert_eq!(PowerState::from_str("\tOff"), Ok(PowerState::Off));

    for invalid in ["", " ", "0", "1", "true", "false", "enabled"] {
        assert_eq!(
            PowerState::from_str(invalid),
            Err(Error::UnknownPowerStateName)
        );
    }
}

#[test]
fn rgb_effect_and_rgb_state_exhaustive_bytes() {
    for byte in 0u8..=u8::MAX {
        let res = RgbEffect::from_raw(byte);
        assert_eq!(RgbEffect::try_from(byte), res);

        match byte {
            0x00 => assert_eq!(res, Ok(RgbEffect::Solid)),
            0x01 => assert_eq!(res, Ok(RgbEffect::Breathing)),
            0x02 => assert_eq!(res, Ok(RgbEffect::Gradient)),
            0x03 => assert_eq!(res, Ok(RgbEffect::Chase)),
            _ => assert_eq!(res, Err(Error::UnknownRgbEffectByte(byte))),
        }

        // Bit 7 (0x80): 0 = enabled, 1 = disabled; bits 1..=0 (0x03): effect;
        // reserved bits 6..=2 (0x7C) are ignored on decode and cleared on encode.
        let state = RgbState::from_raw(byte);
        assert_eq!(RgbState::from(byte), state);
        assert_eq!(state.enabled, (byte & 0x80) == 0);
        assert_eq!(state.effect.raw(), byte & 0x03);
        assert_eq!(state.raw(), byte & 0x83);
        assert_eq!(u8::from(state), byte & 0x83);
    }

    for effect in [
        RgbEffect::Solid,
        RgbEffect::Breathing,
        RgbEffect::Gradient,
        RgbEffect::Chase,
    ] {
        assert_eq!(RgbEffect::from_str(&effect.to_string()), Ok(effect));
    }

    assert_eq!(
        RgbEffect::from_str("  Breathing "),
        Ok(RgbEffect::Breathing)
    );
    assert_eq!(RgbEffect::from_str("CHASE"), Ok(RgbEffect::Chase));

    for invalid in ["", "rainbow", "static", "0"] {
        assert_eq!(
            RgbEffect::from_str(invalid),
            Err(Error::UnknownRgbEffectName)
        );
    }
}

#[test]
fn color_preset_exhaustive_bytes_display_and_from_str() {
    for byte in 0u8..=u8::MAX {
        let res = ColorPreset::from_raw(byte);
        assert_eq!(ColorPreset::try_from(byte), res);

        match byte {
            0x00 => assert_eq!(res, Ok(ColorPreset::Red)),
            0x01 => assert_eq!(res, Ok(ColorPreset::Blue)),
            0x02 => assert_eq!(res, Ok(ColorPreset::Green)),
            0x03 => assert_eq!(res, Ok(ColorPreset::Lilac)),
            0x04 => assert_eq!(res, Ok(ColorPreset::Orange)),
            _ => assert_eq!(res, Err(Error::UnknownColorPresetByte(byte))),
        }
    }

    for preset in [
        ColorPreset::Red,
        ColorPreset::Blue,
        ColorPreset::Green,
        ColorPreset::Lilac,
        ColorPreset::Orange,
    ] {
        assert_eq!(ColorPreset::from_str(&preset.to_string()), Ok(preset));
    }

    assert_eq!(ColorPreset::from_str("PURPLE"), Ok(ColorPreset::Lilac));
    assert_eq!(ColorPreset::from_str(" purple "), Ok(ColorPreset::Lilac));
    assert_eq!(ColorPreset::Lilac.to_string(), "lilac");

    for invalid in ["", "yellow", "white", "0"] {
        assert_eq!(
            ColorPreset::from_str(invalid),
            Err(Error::UnknownColorPresetName)
        );
    }
}

#[test]
fn animation_speed_exhaustive_bytes_display_and_from_str() {
    for byte in 0u8..=u8::MAX {
        let res = AnimationSpeed::from_raw(byte);
        assert_eq!(AnimationSpeed::try_from(byte), res);

        match byte {
            0x00 => assert_eq!(res, Ok(AnimationSpeed::Fastest)),
            0x01 => assert_eq!(res, Ok(AnimationSpeed::Fast)),
            0x02 => assert_eq!(res, Ok(AnimationSpeed::Slow)),
            0x03 => assert_eq!(res, Ok(AnimationSpeed::Slowest)),
            _ => assert_eq!(res, Err(Error::UnknownAnimationSpeedByte(byte))),
        }
    }

    for speed in [
        AnimationSpeed::Fastest,
        AnimationSpeed::Fast,
        AnimationSpeed::Slow,
        AnimationSpeed::Slowest,
    ] {
        assert_eq!(AnimationSpeed::from_str(&speed.to_string()), Ok(speed));
    }

    assert_eq!(
        AnimationSpeed::from_str("  SlowEst\t"),
        Ok(AnimationSpeed::Slowest)
    );

    for invalid in ["", "medium", "0", "3"] {
        assert_eq!(
            AnimationSpeed::from_str(invalid),
            Err(Error::UnknownAnimationSpeedName)
        );
    }
}

#[test]
fn brightness_exhaustive_bytes_and_display() {
    for byte in 0u8..=u8::MAX {
        let b = Brightness::new(byte);
        assert_eq!(Brightness::from(byte), b);
        assert_eq!(b.raw(), byte);
        assert_eq!(u8::from(b), byte);
        assert_eq!(b.to_string(), byte.to_string());
    }

    assert_eq!(Brightness::MIN.raw(), 0x00);
    assert_eq!(Brightness::MAX.raw(), 0xFF);
    assert!(Brightness::MIN < Brightness::MAX);
    assert_eq!(format!("{:03}", Brightness::new(7)), "007");
}
