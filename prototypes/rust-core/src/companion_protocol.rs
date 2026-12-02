//! Versioned, bounded framing for the disposable M1 desktop/companion IPC prototype.
//! Transport and Windows security are implemented by platform-specific adapters.

use std::convert::TryInto;

pub const PROTOCOL_VERSION: u16 = 1;
pub const MIN_FRAME_PAYLOAD: usize = 8;
pub const MAX_FRAME_PAYLOAD: usize = 4_096;
pub const FRAME_PREFIX_BYTES: usize = 4;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u16)]
pub enum MessageType {
    HealthRequest = 1,
    HealthResponse = 2,
    ShutdownRequest = 3,
    ShutdownResponse = 4,
    StartCaptureRequest = 5,
    StartCaptureResponse = 6,
    StopCaptureRequest = 7,
    StopCaptureResponse = 8,
    SessionStatusRequest = 9,
    SessionStatusResponse = 10,
}

impl TryFrom<u16> for MessageType {
    type Error = ProtocolError;

    fn try_from(value: u16) -> Result<Self, Self::Error> {
        match value {
            1 => Ok(Self::HealthRequest),
            2 => Ok(Self::HealthResponse),
            3 => Ok(Self::ShutdownRequest),
            4 => Ok(Self::ShutdownResponse),
            5 => Ok(Self::StartCaptureRequest),
            6 => Ok(Self::StartCaptureResponse),
            7 => Ok(Self::StopCaptureRequest),
            8 => Ok(Self::StopCaptureResponse),
            9 => Ok(Self::SessionStatusRequest),
            10 => Ok(Self::SessionStatusResponse),
            _ => Err(ProtocolError::UnknownMessageType(value)),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Frame {
    pub version: u16,
    pub message_type: MessageType,
    pub request_id: u32,
    pub body: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProtocolError {
    TooShort,
    InvalidLength,
    FrameTooLarge,
    UnsupportedVersion(u16),
    UnknownMessageType(u16),
    ZeroRequestId,
    TrailingOrMissingBytes,
}

impl Frame {
    pub fn new(
        message_type: MessageType,
        request_id: u32,
        body: Vec<u8>,
    ) -> Result<Self, ProtocolError> {
        if request_id == 0 {
            return Err(ProtocolError::ZeroRequestId);
        }
        let payload_len = MIN_FRAME_PAYLOAD
            .checked_add(body.len())
            .ok_or(ProtocolError::InvalidLength)?;
        if payload_len > MAX_FRAME_PAYLOAD {
            return Err(ProtocolError::FrameTooLarge);
        }
        Ok(Self {
            version: PROTOCOL_VERSION,
            message_type,
            request_id,
            body,
        })
    }

    /// Encodes one complete frame. The 4-byte prefix counts all bytes after it.
    pub fn encode(&self) -> Result<Vec<u8>, ProtocolError> {
        if self.version != PROTOCOL_VERSION {
            return Err(ProtocolError::UnsupportedVersion(self.version));
        }
        if self.request_id == 0 {
            return Err(ProtocolError::ZeroRequestId);
        }
        let payload_len = MIN_FRAME_PAYLOAD
            .checked_add(self.body.len())
            .ok_or(ProtocolError::InvalidLength)?;
        if payload_len < MIN_FRAME_PAYLOAD {
            return Err(ProtocolError::InvalidLength);
        }
        if payload_len > MAX_FRAME_PAYLOAD {
            return Err(ProtocolError::FrameTooLarge);
        }

        let mut bytes = Vec::with_capacity(FRAME_PREFIX_BYTES + payload_len);
        bytes.extend_from_slice(&(payload_len as u32).to_le_bytes());
        bytes.extend_from_slice(&self.version.to_le_bytes());
        bytes.extend_from_slice(&(self.message_type as u16).to_le_bytes());
        bytes.extend_from_slice(&self.request_id.to_le_bytes());
        bytes.extend_from_slice(&self.body);
        Ok(bytes)
    }

    /// Decodes exactly one complete frame; callers must first read the 4-byte
    /// prefix and then exactly the declared bounded payload length.
    pub fn decode(bytes: &[u8]) -> Result<Self, ProtocolError> {
        if bytes.len() < FRAME_PREFIX_BYTES + MIN_FRAME_PAYLOAD {
            return Err(ProtocolError::TooShort);
        }
        let declared = u32::from_le_bytes(
            bytes[0..4]
                .try_into()
                .map_err(|_| ProtocolError::InvalidLength)?,
        ) as usize;
        if declared < MIN_FRAME_PAYLOAD {
            return Err(ProtocolError::InvalidLength);
        }
        if declared > MAX_FRAME_PAYLOAD {
            return Err(ProtocolError::FrameTooLarge);
        }
        if bytes.len() != FRAME_PREFIX_BYTES + declared {
            return Err(ProtocolError::TrailingOrMissingBytes);
        }

        let version = u16::from_le_bytes(
            bytes[4..6]
                .try_into()
                .map_err(|_| ProtocolError::InvalidLength)?,
        );
        if version != PROTOCOL_VERSION {
            return Err(ProtocolError::UnsupportedVersion(version));
        }
        let raw_type = u16::from_le_bytes(
            bytes[6..8]
                .try_into()
                .map_err(|_| ProtocolError::InvalidLength)?,
        );
        let message_type = MessageType::try_from(raw_type)?;
        let request_id = u32::from_le_bytes(
            bytes[8..12]
                .try_into()
                .map_err(|_| ProtocolError::InvalidLength)?,
        );
        if request_id == 0 {
            return Err(ProtocolError::ZeroRequestId);
        }

        Ok(Self {
            version,
            message_type,
            request_id,
            body: bytes[12..].to_vec(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_empty_health_request() {
        let frame = Frame::new(MessageType::HealthRequest, 7, vec![]).unwrap();
        let encoded = frame.encode().unwrap();
        assert_eq!(
            u32::from_le_bytes(encoded[0..4].try_into().unwrap()) as usize,
            8
        );
        assert_eq!(Frame::decode(&encoded).unwrap(), frame);
    }

    #[test]
    fn round_trips_bounded_body() {
        let body = vec![0x5a; 512];
        let frame = Frame::new(MessageType::SessionStatusResponse, 42, body).unwrap();
        assert_eq!(Frame::decode(&frame.encode().unwrap()).unwrap(), frame);
    }

    #[test]
    fn rejects_zero_request_id() {
        assert_eq!(
            Frame::new(MessageType::HealthRequest, 0, vec![]),
            Err(ProtocolError::ZeroRequestId)
        );
    }

    #[test]
    fn rejects_oversized_body() {
        assert_eq!(
            Frame::new(MessageType::HealthRequest, 1, vec![0; MAX_FRAME_PAYLOAD]),
            Err(ProtocolError::FrameTooLarge)
        );
    }

    #[test]
    fn rejects_short_frame() {
        assert_eq!(Frame::decode(&[0; 7]), Err(ProtocolError::TooShort));
    }

    #[test]
    fn rejects_declared_length_below_minimum() {
        let mut bytes = vec![0; 12];
        bytes[0..4].copy_from_slice(&7u32.to_le_bytes());
        assert_eq!(Frame::decode(&bytes), Err(ProtocolError::InvalidLength));
    }

    #[test]
    fn rejects_declared_length_above_limit() {
        let mut bytes = vec![0; 12];
        bytes[0..4].copy_from_slice(&((MAX_FRAME_PAYLOAD + 1) as u32).to_le_bytes());
        assert_eq!(Frame::decode(&bytes), Err(ProtocolError::FrameTooLarge));
    }

    #[test]
    fn rejects_truncated_or_trailing_bytes() {
        let frame = Frame::new(MessageType::HealthRequest, 1, vec![]).unwrap();
        let mut encoded = frame.encode().unwrap();
        encoded.push(0);
        assert_eq!(
            Frame::decode(&encoded),
            Err(ProtocolError::TrailingOrMissingBytes)
        );
        encoded.pop();
        encoded.pop();
        assert_eq!(Frame::decode(&encoded), Err(ProtocolError::TooShort));
    }

    #[test]
    fn rejects_unknown_message_type() {
        let mut bytes = Frame::new(MessageType::HealthRequest, 1, vec![])
            .unwrap()
            .encode()
            .unwrap();
        bytes[6..8].copy_from_slice(&999u16.to_le_bytes());
        assert_eq!(
            Frame::decode(&bytes),
            Err(ProtocolError::UnknownMessageType(999))
        );
    }

    #[test]
    fn rejects_unsupported_protocol_version() {
        let mut bytes = Frame::new(MessageType::HealthRequest, 1, vec![])
            .unwrap()
            .encode()
            .unwrap();
        bytes[4..6].copy_from_slice(&2u16.to_le_bytes());
        assert_eq!(
            Frame::decode(&bytes),
            Err(ProtocolError::UnsupportedVersion(2))
        );
    }

    #[test]
    fn rejects_zero_id_in_received_frame() {
        let mut bytes = Frame::new(MessageType::HealthRequest, 1, vec![])
            .unwrap()
            .encode()
            .unwrap();
        bytes[8..12].copy_from_slice(&0u32.to_le_bytes());
        assert_eq!(Frame::decode(&bytes), Err(ProtocolError::ZeroRequestId));
    }
}
