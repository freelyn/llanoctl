#![allow(missing_docs)]

use llano_protocol::{
    AnimationSpeed, Brightness, ColorPreset, Command, ControlMode, DeviceSettings, DeviceState,
    Error, FanPercent, Frame, HID_USAGE, HID_USAGE_PAGE, PowerState, RgbEffect, RgbState,
    USB_PRODUCT_ID, USB_VENDOR_ID, decode, encode, query,
};

fn sample_settings() -> DeviceSettings {
    DeviceSettings {
        fan_percent: FanPercent::new(50).unwrap(),
        power: PowerState::On,
        rgb: RgbState {
            enabled: true,
            effect: RgbEffect::Breathing,
        },
        color_preset: ColorPreset::Lilac,
        animation_speed: AnimationSpeed::Fast,
        brightness: Brightness::new(0x80),
    }
}

#[test]
fn usb_hid_constants() {
    assert_eq!(USB_VENDOR_ID, 0x374A);
    assert_eq!(USB_PRODUCT_ID, 0xB101);
    assert_eq!(HID_USAGE_PAGE, 0xFF00);
    assert_eq!(HID_USAGE, 0x01);
}

#[test]
fn query_frame_matches_spec() {
    const QUERY: Frame = query();
    assert_eq!(
        QUERY.to_bytes(),
        [0x80, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x7F]
    );
}

#[test]
fn encode_update_and_set_host_control() {
    let settings = sample_settings();

    let update = encode(Command::Update, settings);
    assert_eq!(
        update.to_bytes(),
        [0x00, 0x32, 0x00, 0x01, 0x03, 0x01, 0x80, 0x48]
    );

    let host_ctrl = encode(Command::SetHostControl, settings);
    assert_eq!(
        host_ctrl.to_bytes(),
        [0x01, 0x32, 0x00, 0x01, 0x03, 0x01, 0x80, 0x47]
    );
}

#[test]
fn decode_host_and_manual_modes() {
    // Manual mode (0x88), fan 50%, power ON, RGB enabled + Breathing, Lilac, Fast, brightness 0x80
    let manual_frame =
        Frame::from_packet([0x88, 0x32, 0x00, 0x01, 0x03, 0x01, 0x80, 0xC0]).unwrap();
    let state = decode(manual_frame).unwrap();

    assert_eq!(
        state,
        DeviceState {
            control_mode: ControlMode::Manual,
            settings: sample_settings(),
        }
    );

    // Host mode (0x80), fan 100%, power ON, RGB OFF + Chase (0x83), Orange, Slowest, brightness 0xFF
    let host_frame = Frame::from_packet([0x80, 0x64, 0x00, 0x83, 0x04, 0x03, 0xFF, 0x92]).unwrap();
    let state = decode(host_frame).unwrap();

    assert_eq!(
        state,
        DeviceState {
            control_mode: ControlMode::Host,
            settings: DeviceSettings {
                fan_percent: FanPercent::MAX,
                power: PowerState::On,
                rgb: RgbState {
                    enabled: false,
                    effect: RgbEffect::Chase,
                },
                color_preset: ColorPreset::Orange,
                animation_speed: AnimationSpeed::Slowest,
                brightness: Brightness::MAX,
            },
        }
    );
}

#[test]
fn decode_validates_every_byte_position() {
    let valid_payload = [0x80, 0x32, 0x00, 0x01, 0x03, 0x01, 0x80];

    // Byte 0: invalid ControlMode (e.g., host command byte 0x00)
    let mut p = valid_payload;
    p[0] = 0x00;
    assert_eq!(
        decode(Frame::from_payload(p)),
        Err(Error::UnknownControlModeByte(0x00))
    );

    // Byte 1: invalid FanPercent (> 100)
    let mut p = valid_payload;
    p[1] = 101;
    assert_eq!(
        decode(Frame::from_payload(p)),
        Err(Error::InvalidFanPercent(101))
    );

    // Byte 2: invalid PowerState
    let mut p = valid_payload;
    p[2] = 0x02;
    assert_eq!(
        decode(Frame::from_payload(p)),
        Err(Error::UnknownPowerStateByte(0x02))
    );

    // Byte 4: invalid ColorPreset
    let mut p = valid_payload;
    p[4] = 0x05;
    assert_eq!(
        decode(Frame::from_payload(p)),
        Err(Error::UnknownColorPresetByte(0x05))
    );

    // Byte 5: invalid AnimationSpeed
    let mut p = valid_payload;
    p[5] = 0x04;
    assert_eq!(
        decode(Frame::from_payload(p)),
        Err(Error::UnknownAnimationSpeedByte(0x04))
    );
}

#[test]
fn encode_is_const_usable() {
    const SETTINGS: DeviceSettings = DeviceSettings {
        fan_percent: FanPercent::clamped(75),
        power: PowerState::Off,
        rgb: RgbState {
            enabled: false,
            effect: RgbEffect::Solid,
        },
        color_preset: ColorPreset::Red,
        animation_speed: AnimationSpeed::Fastest,
        brightness: Brightness::MIN,
    };
    const FRAME: Frame = encode(Command::Update, SETTINGS);

    assert_eq!(FRAME.payload(), [0x00, 75, 0x01, 0x80, 0x00, 0x00, 0x00]);
}

#[test]
fn captured_hardware_packets() {
    // 1. SET: Host mode (0x01), fan 19%, on, Chase (0x03), Orange (0x04), Slowest (0x03), brightness 20
    let [_, set_host @ ..] = [0x00, 0x01, 0x13, 0x00, 0x03, 0x04, 0x03, 0x14, 0xCD];
    let host_settings = DeviceSettings {
        fan_percent: FanPercent::new(19).unwrap(),
        power: PowerState::On,
        rgb: RgbState {
            enabled: true,
            effect: RgbEffect::Chase,
        },
        color_preset: ColorPreset::Orange,
        animation_speed: AnimationSpeed::Slowest,
        brightness: Brightness::new(20),
    };
    assert_eq!(
        encode(Command::SetHostControl, host_settings).to_bytes(),
        set_host
    );

    // 2. GET: Host control (0x80), fan 19%, lighting active (same settings as above)
    let [_, get_host @ ..] = [0x00, 0x80, 0x13, 0x00, 0x03, 0x04, 0x03, 0x14, 0x4E];
    let frame = Frame::from_packet(get_host).unwrap();
    assert_eq!(
        decode(frame).unwrap(),
        DeviceState {
            control_mode: ControlMode::Host,
            settings: host_settings,
        }
    );

    // 3. SET: Update (0x00), fan 44%, lighting disabled + Solid (0x80), Orange, Slowest, brightness 84
    // Checksum exercises wrapping u8 overflow: sum = 0x107 -> 0x07 -> !0x07 = 0xF8
    let [_, set_update @ ..] = [0x00, 0x00, 0x2C, 0x00, 0x80, 0x04, 0x03, 0x54, 0xF8];
    let update_settings = DeviceSettings {
        fan_percent: FanPercent::new(44).unwrap(),
        power: PowerState::On,
        rgb: RgbState {
            enabled: false,
            effect: RgbEffect::Solid,
        },
        color_preset: ColorPreset::Orange,
        animation_speed: AnimationSpeed::Slowest,
        brightness: Brightness::new(84),
    };
    assert_eq!(
        encode(Command::Update, update_settings).to_bytes(),
        set_update
    );

    // 4. GET: Manual mode (0x88), fan 1%, lighting disabled with Gradient retained (0x82), Orange, Slowest, brightness 20
    // Checksum exercises wrapping u8 overflow: sum = 0x126 -> 0x26 -> !0x26 = 0xD9
    let [_, get_manual @ ..] = [0x00, 0x88, 0x01, 0x00, 0x82, 0x04, 0x03, 0x14, 0xD9];
    let frame = Frame::from_packet(get_manual).unwrap();
    assert_eq!(
        decode(frame).unwrap(),
        DeviceState {
            control_mode: ControlMode::Manual,
            settings: DeviceSettings {
                fan_percent: FanPercent::new(1).unwrap(),
                power: PowerState::On,
                rgb: RgbState {
                    enabled: false,
                    effect: RgbEffect::Gradient,
                },
                color_preset: ColorPreset::Orange,
                animation_speed: AnimationSpeed::Slowest,
                brightness: Brightness::new(20),
            },
        }
    );

    // 5. SET: Query State packet
    let [_, set_query @ ..] = [0x00, 0x80, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x7F];
    assert_eq!(query().to_bytes(), set_query);
}
