use std::{env, fs, println};

use anyhow::{Context, Result, bail};
use serde::Deserialize;
use serde_bencode::value::Value as BValue;
use serde_bytes::ByteBuf;
use serde_json::Value as JValue;
use std::fs::File;
use std::io::prelude::*;

#[derive(Debug, Deserialize)]
struct Node(String, i64);

#[derive(Debug, Deserialize)]
struct TorrentFile {
    path: Vec<String>,
    length: i64,
    #[serde(default)]
    md5sum: Option<String>,
}

#[allow(dead_code)]
#[derive(Debug, Deserialize)]
struct Info {
    pub name: String,
    pub pieces: ByteBuf,
    #[serde(rename = "piece length")]
    pub piece_length: i64,
    #[serde(default)]
    pub md5sum: Option<String>,
    #[serde(default)]
    pub length: Option<i64>,
    #[serde(default)]
    pub files: Option<Vec<TorrentFile>>,
    #[serde(default)]
    pub private: Option<u8>,
    #[serde(default)]
    pub path: Option<Vec<String>>,
    #[serde(default)]
    #[serde(rename = "root hash")]
    pub root_hash: Option<String>,
}

#[derive(Debug, Deserialize)]
struct Torrent {
    info: Info,
    #[serde(default)]
    announce: Option<String>,
    #[serde(default)]
    nodes: Option<Vec<Node>>,
    #[serde(default)]
    encoding: Option<String>,
    #[serde(default)]
    httpseeds: Option<Vec<String>>,
    #[serde(default)]
    #[serde(rename = "announce-list")]
    announce_list: Option<Vec<Vec<String>>>,
    #[serde(default)]
    #[serde(rename = "creation date")]
    creation_date: Option<i64>,
    #[serde(rename = "comment")]
    comment: Option<String>,
    #[serde(default)]
    #[serde(rename = "created by")]
    created_by: Option<String>,
}

fn decode_bencoded_value(encoded: &str) -> Result<JValue> {
    let value: BValue =
        serde_bencode::from_str(encoded).with_context(|| format!("invalid bencode: {encoded}"))?;
    Ok(to_json(value))
}

fn to_json(value: BValue) -> JValue {
    match value {
        BValue::Bytes(b) => JValue::String(String::from_utf8_lossy(&b).into_owned()),
        BValue::Int(i) => JValue::Number(i.into()),
        BValue::List(items) => JValue::Array(items.into_iter().map(to_json).collect()),
        BValue::Dict(map) => JValue::Object(
            map.into_iter()
                .map(|(k, v)| (String::from_utf8_lossy(&k).into_owned(), to_json(v)))
                .collect(),
        ),
    }
}

fn show_info(torrent_file: &str) -> Result<(String, i64)> {
    let mut f = File::open(torrent_file)?;
    let mut contents = Vec::new();
    f.read_to_end(&mut contents)?;
    let torrent: Torrent = serde_bencode::de::from_bytes(&contents)
        .with_context(|| format!("invalid bencode"))?;
    Ok((
        torrent.announce.unwrap_or_else(|| "N/A".into()),
        torrent.info.length.unwrap_or(0),
    ))
}

// Usage: your_program.sh decode "<encoded_value>"
fn main() -> Result<()> {
    let args: Vec<String> = env::args().collect();
    match args.get(1).map(String::as_str) {
        Some("decode") => {
            let encoded = args.get(2).context("missing <encoded_value>")?;
            println!("{}", decode_bencoded_value(encoded)?);
        }
        Some("info") => {
            let torrent_file = args.get(2).context("missing <torrent_file>")?;
            let value = show_info(torrent_file)?;
            println!("Tracker URL: {}", value.0);
            println!("Length: {}", value.1);
        }
        Some(cmd) => bail!("unknown command: {cmd}"),
        None => bail!("usage: <command> [args]"),
    }
    Ok(())
}
