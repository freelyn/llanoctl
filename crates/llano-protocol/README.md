# llano-protocol

> **Language / Язык:** [Русский](README.ru.md) | English

A `no_std`, zero-allocation Rust library implementing the USB HID wire protocol and domain types for controlling the **llano v12 Ultra** laptop cooling pad (VID `0x374A`, PID `0xB101`).

For hardware descriptors, firmware quirks, captured traffic, and fan-curve presets, see the [USB HID Protocol Specification](../../docs/protocol.md).

## Features

- **`no_std` compatible:** no heap allocations; suitable for embedded, daemon, and CLI targets.
- **Type-safe protocol modeling:** rejects out-of-range fan speeds (`> 100%`) and invalid animation speed bytes (`0x04..=0xFF`) that are not clamped by firmware.
- **Validated framing:** `Frame` guarantees a valid 8-byte one's-complement checksum on construction.
- **Clean state separation:** `DeviceSettings` models the mutable 6-byte payload shared by host commands and device responses, while `DeviceState` adds the read-only `ControlMode` reported by the firmware.
- **CLI-friendly conversions:** `Display` and case-insensitive `FromStr` implementations without heap allocation.

## USB HID Identifiers

| Constant | Value | Description |
| --- | --- | --- |
| `USB_VENDOR_ID` | `0x374A` | USB Vendor ID (`HOLTEK`) |
| `USB_PRODUCT_ID` | `0xB101` | USB Product ID (`USB-HID AP`) |
| `HID_USAGE_PAGE` | `0xFF00` | Vendor-defined HID Usage Page |
| `HID_USAGE` | `0x01` | Top-level collection (`Application`) HID Usage |

## Protocol Frame Layout

Communication uses 8-byte frames exchanged over USB HID Feature Reports (`SET_REPORT` / `GET_REPORT`). Byte 7 is the bitwise NOT of the wrapping 8-bit sum of bytes `0..=6` (`!wrapping_sum(payload)`).

| Byte | Host → Device (`encode`) | Device → Host (`decode`) | Notes |
| --- | --- | --- | --- |
| `0` | `Command` (`0x00` / `0x01`) | `ControlMode` (`0x80` / `0x88`) | `0x80` builds an optional state-query frame (`query()`) |
| `1` | `FanPercent` (`0..=100`) | `FanPercent` (`0..=100`) | `0..=1%` = `300 RPM` (does not stop fan); `2..=100%` = `300 + 25 * %` |
| `2` | `PowerState` (`0x00` / `0x01`) | `PowerState` (`0x00` / `0x01`) | Device power (inverted): `0x00` = On, `0x01` = Off |
| `3` | `RgbState` (`RGBSTAT`) | `RgbState` (`RGBSTAT`) | Bit 7: `0` = enabled, `1` = disabled; bits `1..=0`: `RgbEffect` |
| `4` | `ColorPreset` (`0x00..=0x04`) | `ColorPreset` (`0x00..=0x04`) | Applies to `Solid` and `Breathing` only |
| `5` | `AnimationSpeed` (`0x00..=0x03`) | `AnimationSpeed` (`0x00..=0x03`) | Inverted scale: `0x00` = Fastest, `0x03` = Slowest |
| `6` | `Brightness` (`0x00..=0xFF`) | `Brightness` (`0x00..=0xFF`) | Full hardware range; independent of `RgbState::enabled` |
| `7` | Checksum | Checksum | `!wrapping_sum(bytes[0..7])` |

> **Transport framing note:** `llano-protocol` intentionally handles only the 8-byte protocol frame. Prepending or stripping the leading HID `Report ID = 0x00` byte used by 9-byte `hidapi` feature report buffers is the responsibility of the transport layer.

## Quick Start

```rust
use llano_protocol::{
    Command, ControlMode, DeviceState, FanPercent, Frame, decode, encode, query,
};

fn main() -> Result<(), llano_protocol::Error> {
    // Optional: build a state-query frame (mirrors the vendor software's polling loop;
    // direct GET_REPORT also works without sending this packet first).
    let query_frame = query();
    assert_eq!(
        query_frame.to_bytes(),
        [0x80, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x7F]
    );

    // 1. Validate and decode an 8-byte GET_REPORT response (after stripping Report ID 0x00).
    let raw_response = [0x88, 0x01, 0x00, 0x82, 0x04, 0x03, 0x14, 0xD9];
    let frame = Frame::from_packet(raw_response)?;
    let DeviceState {
        control_mode,
        mut settings,
    } = decode(frame)?;
    assert_eq!(control_mode, ControlMode::Manual);

    // 2. Reclaim host control if needed, update the target field, and encode a new frame.
    let command = match control_mode {
        ControlMode::Host => Command::Update,
        ControlMode::Manual => Command::SetHostControl,
    };
    settings.fan_percent = FanPercent::new(50)?;
    let out = encode(command, settings);
    assert_eq!(
        out.to_bytes(),
        [0x01, 0x32, 0x00, 0x82, 0x04, 0x03, 0x14, 0x2F]
    );

    Ok(())
}
```

## Examples & Verification

```bash
# Run examples
cargo run -p llano-protocol --example read_modify_write
cargo run -p llano-protocol --example parse_and_encode

# Run tests, rustdoc checks, and clippy
cargo test -p llano-protocol
RUSTDOCFLAGS="-D warnings" cargo doc -p llano-protocol --no-deps
cargo clippy -p llano-protocol --all-targets
```

## License

Licensed under the [MIT License](../../LICENSE).