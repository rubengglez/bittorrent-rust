use std::fmt::{self, Display};

use anyhow::{Result, ensure};

/// Our peer ID, sent in the handshake and to trackers. Must be exactly 20 bytes.
pub const PEER_ID: [u8; 20] = *b"-CF0001-123456789012";

const PROTOCOL: &[u8; 19] = b"BitTorrent protocol";
pub const HANDSHAKE_LEN: usize = 68;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Peer {
    pub ip: String,
    pub port: u16,
}

impl Display for Peer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}", self.ip, self.port)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Handshake {
    pub reserved: [u8; 8],
    pub info_hash: [u8; 20],
    pub peer_id: [u8; 20],
}

impl Handshake {
    pub fn new(info_hash: [u8; 20]) -> Self {
        Self {
            reserved: [0; 8],
            info_hash,
            peer_id: PEER_ID,
        }
    }

    pub fn to_bytes(&self) -> [u8; HANDSHAKE_LEN] {
        let mut out = [0u8; HANDSHAKE_LEN];
        out[0] = PROTOCOL.len() as u8;
        out[1..20].copy_from_slice(PROTOCOL);
        out[20..28].copy_from_slice(&self.reserved);
        out[28..48].copy_from_slice(&self.info_hash);
        out[48..68].copy_from_slice(&self.peer_id);
        out
    }
}

impl TryFrom<&[u8; HANDSHAKE_LEN]> for Handshake {
    type Error = anyhow::Error;

    fn try_from(buf: &[u8; HANDSHAKE_LEN]) -> Result<Self> {
        ensure!(
            buf[0] as usize == PROTOCOL.len() && &buf[1..20] == PROTOCOL,
            "unexpected protocol string"
        );
        Ok(Self {
            reserved: buf[20..28].try_into()?,
            info_hash: buf[28..48].try_into()?,
            peer_id: buf[48..68].try_into()?,
        })
    }
}

impl Display for Handshake {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "peer_id: {}", hex::encode(self.peer_id))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MessageId {
    Choke = 0,
    Unchoke = 1,
    Interested = 2,
    NotInterested = 3,
    Have = 4,
    Bitfield = 5,
    Request = 6,
    Piece = 7,
    Cancel = 8,
}

/// A length-delimited peer wire message (the length prefix is handled by the framing code).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PeerMessage {
    id: MessageId,
    payload: Vec<u8>,
}

impl PeerMessage {
    pub fn new(id: MessageId, payload: Vec<u8>) -> Self {
        Self { id, payload }
    }

    pub fn request(index: u32, begin: u32, length: u32) -> Self {
        let mut payload = Vec::with_capacity(12);
        payload.extend_from_slice(&index.to_be_bytes());
        payload.extend_from_slice(&begin.to_be_bytes());
        payload.extend_from_slice(&length.to_be_bytes());
        Self::new(MessageId::Request, payload)
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let length = (1 + self.payload.len()) as u32;
        let mut bytes = Vec::with_capacity(4 + 1 + self.payload.len());
        bytes.extend_from_slice(&length.to_be_bytes());
        bytes.push(self.id as u8);
        bytes.extend_from_slice(&self.payload);
        bytes
    }

    pub fn piece_block(&self) -> Result<(u32, u32, &[u8])> {
        ensure!(self.id == MessageId::Piece, "expected piece message, got {:?}", self.id);
        ensure!(self.payload.len() >= 8, "piece message payload too short");
        let index = u32::from_be_bytes(self.payload[0..4].try_into()?);
        let begin = u32::from_be_bytes(self.payload[4..8].try_into()?);
        Ok((index, begin, &self.payload[8..]))
    }

    pub fn is_bitfield(&self) -> bool {
        self.id == MessageId::Bitfield
    }

    pub fn is_unchoke(&self) -> bool {
        self.id == MessageId::Unchoke
    }

    pub fn id(&self) -> MessageId {
        self.id
    }

    pub fn payload(&self) -> &[u8] {
        &self.payload
    }
}

impl TryFrom<&[u8]> for PeerMessage {
    type Error = anyhow::Error;

    /// Parses the message body: the id byte followed by the payload. The length prefix must
    /// already have been stripped.
    fn try_from(body: &[u8]) -> Result<Self> {
        ensure!(!body.is_empty(), "empty peer message body");

        let id = match body[0] {
            0 => MessageId::Choke,
            1 => MessageId::Unchoke,
            2 => MessageId::Interested,
            3 => MessageId::NotInterested,
            4 => MessageId::Have,
            5 => MessageId::Bitfield,
            6 => MessageId::Request,
            7 => MessageId::Piece,
            8 => MessageId::Cancel,
            _ => anyhow::bail!("unknown message ID {}", body[0]),
        };

        Ok(Self::new(id, body[1..].to_vec()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn handshake_round_trips() {
        let info_hash = [7u8; 20];
        let mut hs = Handshake::new(info_hash);
        hs.peer_id = [0xff; 20]; // non-UTF-8 peer id must survive parsing

        let bytes = hs.to_bytes();
        assert_eq!(bytes.len(), HANDSHAKE_LEN);
        assert_eq!(Handshake::try_from(&bytes).unwrap(), hs);
    }

    #[test]
    fn rejects_wrong_protocol_string() {
        let mut bytes = Handshake::new([0; 20]).to_bytes();
        bytes[1] = b'X';
        assert!(Handshake::try_from(&bytes).is_err());
    }

    #[test]
    fn request_encodes_index_begin_length() {
        let msg = PeerMessage::request(4, 0x4000, 0x4000);
        assert_eq!(
            msg.to_bytes(),
            [
                0, 0, 0, 13, 6, // length (1 + 12) and id
                0, 0, 0, 4, // index
                0, 0, 0x40, 0, // begin
                0, 0, 0x40, 0, // length
            ]
        );
    }

    #[test]
    fn parses_piece_block() {
        let body = [7, 0, 0, 0, 2, 0, 0, 0, 16, 0xaa, 0xbb];
        let msg = PeerMessage::try_from(&body[..]).unwrap();
        let (index, begin, block) = msg.piece_block().unwrap();
        assert_eq!((index, begin, block), (2, 16, &[0xaa, 0xbb][..]));
    }

    #[test]
    fn rejects_unknown_message_id() {
        assert!(PeerMessage::try_from(&[42u8][..]).is_err());
    }
}
