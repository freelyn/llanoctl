use crate::error::Error;

/// A validated 8-byte wire protocol frame with an intact checksum.
///
/// A `Frame` consists of a 7-byte payload (`bytes[0..7]`) followed by a
/// one's-complement checksum byte (`bytes[7] == !wrapping_sum(bytes[0..7])`).
/// Every instance is guaranteed to hold a valid checksum—the controller firmware
/// silently discards incoming `SET_REPORT` frames whose checksum does not match.
///
/// This type excludes the leading HID `Report ID` (`0x00`) byte used by
/// 9-byte `hidapi` feature report buffers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(transparent)]
pub struct Frame([u8; 8]);

impl Frame {
    /// Validates a raw 8-byte packet and constructs a [`Frame`].
    ///
    /// # Errors
    ///
    /// Returns [`Error::InvalidFrameChecksum`] if byte 7 does not match the
    /// one's-complement checksum of bytes `0..=6`.
    pub const fn from_packet(packet: [u8; 8]) -> Result<Self, Error> {
        let [payload @ .., got] = packet;
        let expected = Self::checksum(payload);

        if expected != got {
            return Err(Error::InvalidFrameChecksum { expected, got });
        }

        Ok(Self(packet))
    }

    /// Constructs a [`Frame`] from a 7-byte payload by computing and appending
    /// its checksum byte.
    #[must_use]
    pub const fn from_payload(payload: [u8; 7]) -> Self {
        let [b0, b1, b2, b3, b4, b5, b6] = payload;
        let checksum = Self::checksum(payload);

        Self([b0, b1, b2, b3, b4, b5, b6, checksum])
    }

    /// Returns the 7-byte payload without the trailing checksum byte.
    #[must_use]
    pub const fn payload(self) -> [u8; 7] {
        let [payload @ .., _] = self.0;
        payload
    }

    /// Returns a shared reference to the underlying 8-byte wire frame.
    #[must_use]
    pub const fn as_bytes(&self) -> &[u8; 8] {
        &self.0
    }

    /// Returns the underlying 8-byte wire frame by value.
    #[must_use]
    pub const fn to_bytes(self) -> [u8; 8] {
        self.0
    }

    const fn checksum(payload: [u8; 7]) -> u8 {
        let mut sum: u8 = 0;
        let mut i = 0;

        while i < payload.len() {
            sum = sum.wrapping_add(payload[i]);
            i += 1;
        }

        !sum
    }
}

impl TryFrom<[u8; 8]> for Frame {
    type Error = Error;

    fn try_from(packet: [u8; 8]) -> Result<Self, Self::Error> {
        Self::from_packet(packet)
    }
}

impl From<[u8; 7]> for Frame {
    fn from(payload: [u8; 7]) -> Self {
        Self::from_payload(payload)
    }
}

impl From<Frame> for [u8; 8] {
    fn from(frame: Frame) -> Self {
        frame.to_bytes()
    }
}

impl AsRef<[u8; 8]> for Frame {
    fn as_ref(&self) -> &[u8; 8] {
        self.as_bytes()
    }
}

impl AsRef<[u8]> for Frame {
    fn as_ref(&self) -> &[u8] {
        self.as_bytes()
    }
}
