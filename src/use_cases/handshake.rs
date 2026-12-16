use std::time::Duration;

use anyhow::{Context, ensure};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpStream,
    net::tcp::{OwnedReadHalf, OwnedWriteHalf},
    time::timeout,
};

use crate::{
    torrent::Torrent,
    types::{HANDSHAKE_LEN, Handshake},
};

const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
const HANDSHAKE_TIMEOUT: Duration = Duration::from_secs(10);

pub async fn handshake(
    torrent: &Torrent,
    peer_ip_addr: String,
) -> anyhow::Result<(OwnedReadHalf, OwnedWriteHalf)> {
    let hash = torrent.info.hash()?;
    let stream = timeout(CONNECT_TIMEOUT, TcpStream::connect(&peer_ip_addr))
        .await
        .with_context(|| format!("timed out connecting to {}", peer_ip_addr))??;
    let (mut reader, mut writer) = stream.into_split();

    writer.write_all(&Handshake::new(hash).to_bytes()).await?;
    writer.flush().await?;

    let mut buf = [0u8; HANDSHAKE_LEN];
    timeout(HANDSHAKE_TIMEOUT, reader.read_exact(&mut buf))
        .await
        .with_context(|| format!("timed out waiting for handshake from {}", peer_ip_addr))??;
    let response = Handshake::try_from(&buf)?;
    ensure!(
        response.info_hash == hash,
        "peer responded with a different info hash"
    );

    println!("Peer ID: {}", hex::encode(response.peer_id));

    Ok((reader, writer))
}
