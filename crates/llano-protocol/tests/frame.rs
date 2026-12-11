#![allow(missing_docs)]

use llano_protocol::{Error, Frame};

#[test]
fn payload_and_packet_roundtrip() {
    let payload = [0x80, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00];
    let frame = Frame::from_payload(payload);

    assert_eq!(
        frame.to_bytes(),
        [0x80, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x7F]
    );
    assert_eq!(
        frame.as_bytes(),
        &[0x80, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x7F]
    );
    assert_eq!(frame.payload(), payload);
    assert_eq!(Frame::from_packet(frame.to_bytes()), Ok(frame));
}

#[test]
fn checksum_all_zeros_and_wrapping_overflow() {
    let zero_frame = Frame::from_payload([0x00; 7]);
    assert_eq!(zero_frame.to_bytes()[7], 0xFF);
    assert_eq!(Frame::from_packet(zero_frame.to_bytes()), Ok(zero_frame));

    // 0xFF + 0x01 wraps to 0x00 -> !0x00 == 0xFF
    let wrap_frame = Frame::from_payload([0xFF, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00]);
    assert_eq!(wrap_frame.to_bytes()[7], 0xFF);
    assert_eq!(Frame::from_packet(wrap_frame.to_bytes()), Ok(wrap_frame));
}

#[test]
fn rejects_every_invalid_checksum() {
    let payload = [0x01, 0x32, 0x00, 0x01, 0x03, 0x01, 0x80];
    let valid = Frame::from_payload(payload);
    let expected = valid.to_bytes()[7];

    for got in 0u8..=u8::MAX {
        let mut packet = valid.to_bytes();
        packet[7] = got;

        if got == expected {
            assert_eq!(Frame::from_packet(packet), Ok(valid));
        } else {
            assert_eq!(
                Frame::from_packet(packet),
                Err(Error::InvalidFrameChecksum { expected, got })
            );
        }
    }
}

#[test]
fn frame_trait_conversions() {
    let payload = [0x80, 0x32, 0x00, 0x01, 0x03, 0x01, 0x80];
    let frame = Frame::from(payload);

    let bytes: [u8; 8] = frame.into();
    assert_eq!(Frame::try_from(bytes), Ok(frame));

    let array_ref: &[u8; 8] = frame.as_ref();
    let slice_ref: &[u8] = frame.as_ref();
    assert_eq!(array_ref, &bytes);
    assert_eq!(slice_ref, &bytes[..]);
}

#[test]
fn const_frame_construction() {
    const FRAME: Frame = Frame::from_payload([0x80, 0, 0, 0, 0, 0, 0]);
    const PAYLOAD: [u8; 7] = FRAME.payload();
    const BYTES: [u8; 8] = FRAME.to_bytes();

    assert_eq!(PAYLOAD, [0x80, 0, 0, 0, 0, 0, 0]);
    assert_eq!(BYTES[7], 0x7F);
}
