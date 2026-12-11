mod bencode;
mod cli;
mod client;
mod torrent;
mod types;

use std::println;

use anyhow::{ensure, Result};
use clap::Parser;

use cli::{Cli, Command};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpStream,
};
use torrent::Torrent;

use crate::types::{Handshake, HANDSHAKE_LEN};

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();
    match cli.command {
        Command::Decode { encoded_value } => {
            let value = bencode::decode(encoded_value.as_bytes())?;
            println!("{}", bencode::to_json(value));
        }
        Command::Info { torrent } => {
            let torrent: Torrent = Torrent::try_from(torrent)?;
            println!("Tracker URL: {}", torrent.tracker_url());
            println!("Length: {}", torrent.info.total_length());
            println!("Info Hash: {}", torrent.info.get_hash()?);
            println!("Piece Length: {}", torrent.info.piece_length);
            println!("Piece Hashes:");
            for piece in torrent.info.piece() {
                println!("{}", piece);
            }
        }
        Command::Peers { torrent } => {
            let torrent: Torrent = Torrent::try_from(torrent)?;
            let peers = torrent.get_peers().await?;
            for peer in peers {
                println!("{}", peer);
            }
        }
        Command::Handshake { peer_ip_addr, torrent } => {
            let torrent: Torrent = Torrent::try_from(torrent)?;
            let hash = torrent.info.hash()?;
            let mut stream = TcpStream::connect(peer_ip_addr).await?;

            stream.write_all(&Handshake::new(hash).to_bytes()).await?;
            stream.flush().await?;

            let mut buf = [0u8; HANDSHAKE_LEN];
            stream.read_exact(&mut buf).await?;
            let response = Handshake::try_from(&buf)?;
            ensure!(response.info_hash == hash, "peer responded with a different info hash");

            println!("Peer ID: {}", hex::encode(response.peer_id));
        }
    }
    Ok(())
}
