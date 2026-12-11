use std::{hash::Hash, net::Ipv4Addr, path::PathBuf};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use serde_bytes::ByteBuf;

use crate::{client::Client, types::Peer};

/// The parts of the tracker's bencoded announce response that we use.
#[derive(Debug, Deserialize)]
struct TrackerResponse {
    peers: ByteBuf,
}

/// A parsed `.torrent` metainfo file. Only the fields the program reads are
/// modelled; serde ignores the rest.
#[derive(Debug, Deserialize)]
pub struct Torrent {
    pub info: Info,
    #[serde(default)]
    pub announce: Option<String>,
}

#[allow(dead_code)]
#[derive(Debug, Deserialize, Hash, PartialEq, Eq, Serialize)]
pub struct Info {
    pub name: String,
    pub pieces: ByteBuf,
    #[serde(rename = "piece length")]
    pub piece_length: i64,
    /// Present for single-file torrents.
    #[serde(default)]
    pub length: Option<i64>,
    /// Present for multi-file torrents.
    #[serde(default)]
    pub files: Option<Vec<TorrentFile>>,
}

#[derive(Debug, Deserialize, Hash, PartialEq, Eq, Serialize)]
pub struct TorrentFile {
    pub length: i64,
}

impl Torrent {
    /// Tracker URL, or `"N/A"` when the torrent has no `announce` key.
    pub fn tracker_url(&self) -> &str {
        self.announce.as_deref().unwrap_or("N/A")
    }

    pub async fn get_peers(&self) -> Result<Vec<Peer>> {
        let announce = self
            .announce
            .as_deref()
            .context("torrent has no `announce` URL")?;
        let client = Client::new();

        let params = [
            ("info_hash", percent_encode(&self.info.hash()?)),
            ("peer_id", percent_encode(PEER_ID.as_bytes())),
            ("port", "6881".to_string()),
            ("uploaded", "0".to_string()),
            ("downloaded", "0".to_string()),
            ("left", self.info.total_length().to_string()),
            ("compact", "1".to_string()),
        ];
        let query = params
            .iter()
            .map(|(k, v)| format!("{}={}", k, v))
            .collect::<Vec<String>>()
            .join("&");
        let separator = if announce.contains('?') { '&' } else { '?' };
        let url = format!("{}{}{}", announce, separator, query);

        let response = client.get(&url).await?;
        let tracker: TrackerResponse =
            serde_bencode::from_bytes(&response).context("failed to decode tracker response")?;

        // Compact format: each peer is 6 bytes, a 4-byte IPv4 address followed
        // by a 2-byte big-endian port.
        if tracker.peers.len() % 6 != 0 {
            anyhow::bail!(
                "compact peers blob is {} bytes, not a multiple of 6",
                tracker.peers.len()
            );
        }
        let peers = tracker
            .peers
            .chunks_exact(6)
            .map(|chunk| Peer {
                ip: Ipv4Addr::new(chunk[0], chunk[1], chunk[2], chunk[3]).to_string(),
                port: u16::from_be_bytes([chunk[4], chunk[5]]),
            })
            .collect();
        Ok(peers)
    }
}

/// Our client's peer ID. Must be exactly 20 bytes.
const PEER_ID: &str = "-CF0001-123456789012";

/// Percent-encodes every byte that is not an RFC 3986 unreserved character.
fn percent_encode(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 3);
    for &b in bytes {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{:02X}", b));
        }
    }
    out
}

impl TryFrom<PathBuf> for Torrent {
    type Error = anyhow::Error;

    fn try_from(path: PathBuf) -> Result<Self, Self::Error> {
        let bytes =
            std::fs::read(&path).with_context(|| format!("failed to read {}", path.display()))?;
        serde_bencode::from_bytes(&bytes).context("invalid torrent file")
    }
}

impl Info {
    /// Total size in bytes: the single-file length, or the sum over all files.
    pub fn total_length(&self) -> i64 {
        match (self.length, &self.files) {
            (Some(length), _) => length,
            (None, Some(files)) => files.iter().map(|f| f.length).sum(),
            (None, None) => 0,
        }
    }

    /// The raw 20-byte SHA-1 of the bencoded info dictionary.
    pub fn hash(&self) -> Result<[u8; 20]> {
        use sha1::{Digest, Sha1};

        let mut hasher = Sha1::new();

        let bencoded = serde_bencode::to_bytes(&self).context("failed to encode info dict")?;
        hasher.update(&bencoded);
        Ok(hasher.finalize().into())
    }

    /// Hex form of the info hash, for display.
    pub fn get_hash(&self) -> Result<String> {
        Ok(hex::encode(self.hash()?))
    }

    pub fn piece(&self) -> impl Iterator<Item = String> {
        self.pieces.chunks(20).map(hex::encode)
    }
}
