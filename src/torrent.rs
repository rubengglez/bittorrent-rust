use std::{hash::Hash, path::PathBuf};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use serde_bytes::ByteBuf;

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

    pub fn get_hash(&self) -> Result<String> {
        use sha1::{Digest, Sha1};

        let mut hasher = Sha1::new();

        let bencoded = serde_bencode::to_bytes(&self).context("failed to encode info dict")?;
        hasher.update(&bencoded);
        Ok(hex::encode(hasher.finalize()))
    }

    pub fn piece(&self) -> impl Iterator<Item = String> {
        self.pieces.chunks(20).map(hex::encode)
    }
}
