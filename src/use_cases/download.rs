use std::{path::PathBuf, time::Duration};

use anyhow::{Context, Result, anyhow, bail, ensure};
use sha1::{Digest, Sha1};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::tcp::{OwnedReadHalf, OwnedWriteHalf},
    time::timeout,
};

use crate::{
    torrent::Torrent,
    types::{MessageId, PeerMessage},
    use_cases::handshake::handshake,
};

/// Block size requested from peers: 2^14 bytes, the de-facto maximum.
const BLOCK_SIZE: u32 = 1 << 14;
const IO_TIMEOUT: Duration = Duration::from_secs(30);
/// Upper bound on a single message body. A piece block is 16 KiB, so anything far larger
/// than that is a corrupt or hostile length prefix.
const MAX_MESSAGE_LEN: usize = 1 << 20;

pub async fn download(torrent: &Torrent, file_where_save: PathBuf) -> Result<()> {
    let peers = torrent.get_peers().await?;
    ensure!(!peers.is_empty(), "no peers found");

    let pieces = torrent.info.num_pieces();
    let mut file = tokio::fs::File::create(&file_where_save)
        .await
        .with_context(|| format!("failed to create {}", file_where_save.display()))?;

    let mut last_error = None;
    let mut number_pieces_downloaded = 0;
    for peer in peers {
        let addr = peer.to_string();

        if number_pieces_downloaded >= pieces {
            break;
        }

        let (mut reader, mut writer) = handshake(torrent, addr.clone()).await?;

        let _ = expect(&mut reader, "bitfield", |m| m.is_bitfield()).await?;

        send(
            &mut writer,
            &PeerMessage::new(MessageId::Interested, vec![]),
        )
        .await?;
        expect(&mut reader, "unchoke", |m| m.is_unchoke()).await?;

        for piece_index in 0..pieces as u32 {
            let piece_size = torrent.info.piece_size(piece_index)?;
            let expected_hash = torrent.info.piece_hash(piece_index)?;

            println!(
                "Downloading piece {} from peer {} and has hash {:?}",
                piece_index, addr, expected_hash
            );

            match download_from_peer(
                torrent,
                addr.clone(),
                piece_index,
                piece_size,
                &expected_hash,
                &mut reader,
                &mut writer,
            )
            .await
            {
                Ok(data) => {
                    file.write_all(&data).await.with_context(|| {
                        format!("failed to write {}", file_where_save.display())
                    })?;
                    println!(
                        "Wrote piece {} to {}",
                        piece_index,
                        file_where_save.display()
                    );
                    file.flush().await.with_context(|| {
                        format!("failed to flush {}", file_where_save.display())
                    })?;
                    println!(
                        "Flushed piece {} to {}",
                        piece_index,
                        file_where_save.display()
                    );
                    number_pieces_downloaded += 1;
                }
                Err(err) => {
                    eprintln!("peer {} failed: {:#}", addr, err);
                    last_error = Some(err);
                }
            }
        }
    }

    if last_error.is_none() {
        return Ok(());
    }

    Err(last_error.unwrap_or_else(|| anyhow!("no peers found")))
}

/// Downloads one piece from one peer and returns it only if its hash matches.
async fn download_from_peer(
    _torrent: &Torrent,
    _peer_addr: String,
    piece_index: u32,
    piece_size: u32,
    expected_hash: &[u8; 20],
    reader: &mut OwnedReadHalf,
    writer: &mut OwnedWriteHalf,
) -> Result<Vec<u8>> {
    // let bitfield = expect(reader, "bitfield", |m| m.is_bitfield()).await?;
    /*  ensure!(
           peer_has_piece(bitfield.payload(), piece_index),
           "peer does not have piece {}",
           piece_index
       );
    */
    // send(writer, &PeerMessage::new(MessageId::Interested, vec![])).await?;
    // expect(reader, "unchoke", |m| m.is_unchoke()).await?;

    let mut data = vec![0u8; piece_size as usize];
    let mut begin = 0u32;
    while begin < piece_size {
        let length = BLOCK_SIZE.min(piece_size - begin);
        send(writer, &PeerMessage::request(piece_index, begin, length)).await?;

        let reply = expect(reader, "piece", |m| m.id() == MessageId::Piece).await?;
        let (index, offset, block) = reply.piece_block()?;
        ensure!(
            index == piece_index && offset == begin && block.len() == length as usize,
            "unexpected block: piece {} offset {} len {}, expected piece {} offset {} len {}",
            index,
            offset,
            block.len(),
            piece_index,
            begin,
            length
        );

        data[begin as usize..(begin + length) as usize].copy_from_slice(block);
        begin += length;
    }

    let actual_hash: [u8; 20] = Sha1::digest(&data).into();
    ensure!(
        actual_hash == *expected_hash,
        "hash mismatch for piece {}",
        piece_index
    );

    Ok(data)
}

/// Reads messages until one matches `pred`, skipping keep-alives and other messages.
/// Fails if the peer chokes us or stops responding.
async fn expect(
    reader: &mut OwnedReadHalf,
    what: &str,
    pred: impl Fn(&PeerMessage) -> bool,
) -> Result<PeerMessage> {
    loop {
        let Some(message) = timeout(IO_TIMEOUT, read_message(reader))
            .await
            .with_context(|| format!("timed out waiting for {}", what))??
        else {
            continue; // keep-alive
        };

        if message.id() == MessageId::Choke {
            bail!("peer choked us while waiting for {}", what);
        }
        if pred(&message) {
            return Ok(message);
        }
    }
}

async fn send(writer: &mut OwnedWriteHalf, message: &PeerMessage) -> Result<()> {
    timeout(IO_TIMEOUT, async {
        writer.write_all(&message.to_bytes()).await?;
        writer.flush().await
    })
    .await
    .context("timed out sending message to peer")??;
    Ok(())
}

/// Checks the peer's bitfield: bit 7 of byte 0 is piece 0, bit 0 of byte 0 is piece 7, etc.
fn peer_has_piece(bitfield: &[u8], piece_index: u32) -> bool {
    let byte = piece_index as usize / 8;
    let bit = 7 - (piece_index % 8);
    bitfield.get(byte).is_some_and(|b| b & (1 << bit) != 0)
}

pub async fn read_message(reader: &mut OwnedReadHalf) -> Result<Option<PeerMessage>> {
    let mut length_buf = [0u8; 4];
    reader
        .read_exact(&mut length_buf)
        .await
        .context("failed to read message length")?;
    let length = u32::from_be_bytes(length_buf) as usize;

    if length == 0 {
        return Ok(None);
    }
    ensure!(
        length <= MAX_MESSAGE_LEN,
        "peer message length {} exceeds limit",
        length
    );

    let mut body = vec![0u8; length];
    reader
        .read_exact(&mut body)
        .await
        .context("failed to read message body")?;
    Ok(Some(PeerMessage::try_from(&body[..])?))
}
