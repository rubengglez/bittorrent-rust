mod bencode;
mod cli;
mod torrent;

use std::println;

use anyhow::Result;
use clap::Parser;

use cli::{Cli, Command};
use torrent::Torrent;

fn main() -> Result<()> {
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
            for piece in torrent.info.pieces.chunks(20) {
                println!("{}", hex::encode(piece));
            }
        }
    }
    Ok(())
}
