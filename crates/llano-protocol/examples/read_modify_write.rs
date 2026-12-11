//! End-to-end Read-Modify-Write example with 9-byte HID Feature Report framing.

use llano_protocol::{
    Brightness, Command, ControlMode, DeviceState, Error, FanPercent, Frame, HID_USAGE,
    HID_USAGE_PAGE, USB_PRODUCT_ID, USB_VENDOR_ID, decode, encode, query,
};

const HID_REPORT_ID: u8 = 0x00;

fn to_hid_report(frame: Frame) -> [u8; 9] {
    let bytes = frame.to_bytes();
    [
        HID_REPORT_ID,
        bytes[0],
        bytes[1],
        bytes[2],
        bytes[3],
        bytes[4],
        bytes[5],
        bytes[6],
        bytes[7],
    ]
}

fn from_hid_report([report_id, packet @ ..]: [u8; 9]) -> Result<Frame, Error> {
    assert_eq!(report_id, HID_REPORT_ID, "unexpected HID Report ID");
    Frame::from_packet(packet)
}

fn print_hex(label: &str, bytes: &[u8]) {
    print!("{label}:");
    for byte in bytes {
        print!(" {byte:02X}");
    }
    println!();
}

fn main() -> Result<(), Error> {
    println!(
        "Target HID interface: VID={USB_VENDOR_ID:#06X}, PID={USB_PRODUCT_ID:#06X}, \
         UsagePage={HID_USAGE_PAGE:#06X}, Usage={HID_USAGE:#04X}"
    );

    // Optional: build a state-query report for SET_REPORT (mirrors the vendor polling loop;
    // direct GET_REPORT also works without sending this packet first).
    let query_report = to_hid_report(query());
    print_hex("SET_REPORT (query)   ", &query_report);

    // 1. Decode a captured 9-byte GET_REPORT response from the cooling pad
    //    (Manual mode, fan 1%, power on, RGB disabled with Gradient retained, Orange, Slowest, brightness 20).
    let raw_response = [0x00, 0x88, 0x01, 0x00, 0x82, 0x04, 0x03, 0x14, 0xD9];
    print_hex("GET_REPORT (response)", &raw_response);

    let frame = from_hid_report(raw_response)?;
    let DeviceState {
        control_mode,
        mut settings,
    } = decode(frame)?;

    println!(
        "Current state: mode={control_mode}, fan={}% (~{} RPM), power={}, rgb_on={}, \
         effect={}, color={}, speed={}, brightness={}",
        settings.fan_percent,
        settings.fan_percent.estimated_rpm(),
        settings.power,
        settings.rgb.enabled,
        settings.rgb.effect,
        settings.color_preset,
        settings.animation_speed,
        settings.brightness,
    );

    // 2. Reclaim host control if the device is currently in manual mode.
    let command = match control_mode {
        ControlMode::Host => Command::Update,
        ControlMode::Manual => Command::SetHostControl,
    };

    // 3. Modify only the fields we want to change; untouched fields remain preserved.
    settings.fan_percent = FanPercent::new(60)?;
    settings.rgb.enabled = true;
    settings.brightness = Brightness::new(180);

    // 4. Encode the outgoing command frame and wrap it as a 9-byte HID Feature Report.
    let out_frame = encode(command, settings);
    let out_report = to_hid_report(out_frame);
    print_hex("SET_REPORT (apply)   ", &out_report);

    assert_eq!(
        out_frame.to_bytes(),
        [0x01, 0x3C, 0x00, 0x02, 0x04, 0x03, 0xB4, 0x05]
    );

    Ok(())
}
