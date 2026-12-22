mod bencode;
mod cli;
mod client;
mod torrent;
mod types;
mod use_cases;

use anyhow::Result;
use clap::Parser;

use cli::{Cli, Command};
use torrent::Torrent;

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
        Command::Handshake {
            peer_ip_addr,
            torrent,
        } => {
            let torrent: Torrent = Torrent::try_from(torrent)?;
            use_cases::handshake::handshake(&torrent, peer_ip_addr).await?;
        }
        Command::DownloadPiece {
            torrent,
            output: file_to_download,
            piece_index,
        } => {
            let torrent: Torrent = Torrent::try_from(torrent)?;
            use_cases::download_piece::download_piece(&torrent, file_to_download, piece_index)
                .await?;
        },
        Command::Download {
            torrent,
            output: file_to_download,
        } => {
            let torrent: Torrent = Torrent::try_from(torrent)?;
            use_cases::download::download(&torrent, file_to_download).await?;
        }
    }
    Ok(())
}
