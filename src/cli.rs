use std::path::PathBuf;

use clap::{Parser, Subcommand};

#[derive(Debug, Parser)]
#[command(name = "your_program", about = "A BitTorrent client")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// Decode a bencoded value and print it as JSON.
    Decode {
        /// The bencoded value to decode.
        encoded_value: String,
    },
    /// Print tracker URL and total length of a torrent file.
    Info {
        /// Path to a .torrent file.
        torrent: PathBuf,
    },
    Peers {
        /// Path to a .torrent file.
        torrent: PathBuf,
    },
    Handshake {
        /// Path to a .torrent file.
        torrent: PathBuf,
        /// ID and Port address ip:port
        peer_ip_addr: String,
    },
    #[command(name = "download_piece")]
    DownloadPiece {
        /// Path to a .torrent file.
        torrent: PathBuf,
        /// Path to the file to download the piece into.
        #[arg(long, short = 'o')]
        output: PathBuf,
        /// Piece index to download.
        #[arg(long, short = 'p')]
        piece_index: u32,
    },
    Download {
        /// Path to a .torrent file.
        torrent: PathBuf,
        /// Path to the file to download the piece into.
        #[arg(long, short = 'o')]
        output: PathBuf,
    },
}
