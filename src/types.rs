use std::fmt::{self, Display};

use anyhow::{ensure, Result};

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
}
