//! A `no_std` protocol codec and domain type library for controlling the
//! **llano v12 Ultra** USB HID laptop cooling pad.
//!
//! # Protocol Overview
//!
//! Communication uses 8-byte protocol frames exchanged via USB HID Feature
//! Reports (`SET_REPORT` / `GET_REPORT`). Each [`Frame`] consists of a 7-byte
//! payload followed by a one's-complement checksum (`!wrapping_sum(payload)`)
//! in byte 7:
//!
//! | Byte | Host → Device ([`encode`]) | Device → Host ([`decode`]) |
//! | ---- | -------------------------- | -------------------------- |
//! | `0`  | [`Command`]                | [`ControlMode`]            |
//! | `1`  | [`FanPercent`]             | [`FanPercent`]             |
//! | `2`  | [`PowerState`]             | [`PowerState`]             |
//! | `3`  | [`RgbState`]               | [`RgbState`]               |
//! | `4`  | [`ColorPreset`]            | [`ColorPreset`]            |
//! | `5`  | [`AnimationSpeed`]         | [`AnimationSpeed`]         |
//! | `6`  | [`Brightness`]             | [`Brightness`]             |
//! | `7`  | Checksum                   | Checksum                   |
//!
//! HID transport framing (such as prepending or stripping the leading
//! `Report ID = 0x00` byte in 9-byte `hidapi` feature report buffers) is
//! intentionally left to the transport layer.
//!
//! # Read-Modify-Write Example
//!
//! ```
//! use llano_protocol::{
//!     Command, ControlMode, DeviceState, FanPercent, Frame, decode, encode, query,
//! };
//!
//! // Optional: build a state-query frame mirroring the vendor software's polling loop.
//! let query_frame = query();
//! assert_eq!(
//!     query_frame.to_bytes(),
//!     [0x80, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x7F]
//! );
//!
//! // 1. Validate and decode an 8-byte GET_REPORT response (after stripping Report ID 0x00).
//! let raw_response = [0x88, 0x01, 0x00, 0x82, 0x04, 0x03, 0x14, 0xD9];
//! let frame = Frame::from_packet(raw_response)?;
//! let DeviceState {
//!     control_mode,
//!     mut settings,
//! } = decode(frame)?;
//! assert_eq!(control_mode, ControlMode::Manual);
//!
//! // 2. Reclaim host control if needed, update the target field, and encode a new frame.
//! let command = match control_mode {
//!     ControlMode::Host => Command::Update,
//!     ControlMode::Manual => Command::SetHostControl,
//! };
//! settings.fan_percent = FanPercent::new(50)?;
//! let out = encode(command, settings);
//! assert_eq!(
//!     out.to_bytes(),
//!     [0x01, 0x32, 0x00, 0x82, 0x04, 0x03, 0x14, 0x2F]
//! );
//! # Ok::<(), llano_protocol::Error>(())
//! ```

#![no_std]
#![warn(missing_docs)]

mod codec;
mod error;
mod frame;
mod state;
mod types;

/// USB Vendor ID (`VID`) of the cooling pad's Holtek USB HID bridge.
///
/// Because `0x374A:0xB101` is shared across generic Holtek HID bridges,
/// transport discovery should also match [`HID_USAGE_PAGE`] and [`HID_USAGE`].
pub const USB_VENDOR_ID: u16 = 0x374A;

/// USB Product ID (`PID`) of the cooling pad's Holtek USB HID bridge.
pub const USB_PRODUCT_ID: u16 = 0xB101;

/// Vendor-defined HID Usage Page of the device's top-level collection.
pub const HID_USAGE_PAGE: u16 = 0xFF00;

/// Top-level collection (`Application`) HID Usage within [`HID_USAGE_PAGE`].
pub const HID_USAGE: u16 = 0x01;

pub use self::codec::{decode, encode, query};
pub use self::error::Error;
pub use self::frame::Frame;
pub use self::state::{DeviceSettings, DeviceState};
pub use self::types::{
    AnimationSpeed, Brightness, ColorPreset, Command, ControlMode, FanPercent, PowerState,
    RgbEffect, RgbState,
};
