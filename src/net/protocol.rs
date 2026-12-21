use crate::models::HashMode;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::io::{self, Read, Write};

pub const MAGIC: &[u8; 4] = b"TSHR";
pub const PROTOCOL_VERSION: u16 = 4;
pub const HEADER_SIZE: usize = 24;
pub const BLOCK_HEADER_SIZE: usize = 44;
pub const CHUNK_SIZE: usize = 256 * 1024; // 256 KB streaming chunks

pub const MSG_HELLO: u16 = 1;
pub const MSG_HELLO_ACK: u16 = 2;
pub const MSG_MANIFEST: u16 = 3;
pub const MSG_ACCEPT: u16 = 4;
pub const MSG_BLOCK: u16 = 5;
pub const MSG_FILE_DONE: u16 = 6;
pub const MSG_FILE_DONE_ACK: u16 = 7;
pub const MSG_SESSION_DONE: u16 = 8;
pub const MSG_CANCEL: u16 = 9;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(dead_code)]
pub struct FrameHeader {
    pub version: u16,
    pub msg_type: u16,
    pub session_id: u64,
    pub payload_len: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[allow(dead_code)]
pub struct BlockHeader {
    pub session_id: u64,
    pub file_id: u64,
    pub block_index: u64,
    pub block_size: u64,
    pub checksum: [u8; 12],
}

pub fn encode_header(msg_type: u16, session_id: u64, payload_len: u64) -> [u8; HEADER_SIZE] {
    let mut buf = [0u8; HEADER_SIZE];
    buf[0..4].copy_from_slice(MAGIC);
    buf[4..6].copy_from_slice(&PROTOCOL_VERSION.to_be_bytes());
    buf[6..8].copy_from_slice(&msg_type.to_be_bytes());
    buf[8..16].copy_from_slice(&session_id.to_be_bytes());
    buf[16..24].copy_from_slice(&payload_len.to_be_bytes());
    buf
}

pub fn decode_header(buf: &[u8]) -> Option<FrameHeader> {
    if buf.len() < HEADER_SIZE || &buf[0..4] != MAGIC {
        return None;
    }
    let version = u16::from_be_bytes([buf[4], buf[5]]);
    let msg_type = u16::from_be_bytes([buf[6], buf[7]]);
    let session_id = u64::from_be_bytes(buf[8..16].try_into().ok()?);
    let payload_len = u64::from_be_bytes(buf[16..24].try_into().ok()?);
    Some(FrameHeader {
        version,
        msg_type,
        session_id,
        payload_len,
    })
}

pub fn encode_block_header(hdr: &BlockHeader) -> [u8; BLOCK_HEADER_SIZE] {
    let mut buf = [0u8; BLOCK_HEADER_SIZE];
    buf[0..8].copy_from_slice(&hdr.session_id.to_be_bytes());
    buf[8..16].copy_from_slice(&hdr.file_id.to_be_bytes());
    buf[16..24].copy_from_slice(&hdr.block_index.to_be_bytes());
    buf[24..32].copy_from_slice(&hdr.block_size.to_be_bytes());
    buf[32..44].copy_from_slice(&hdr.checksum);
    buf
}

pub fn decode_block_header(buf: &[u8]) -> Option<BlockHeader> {
    if buf.len() < BLOCK_HEADER_SIZE {
        return None;
    }
    let session_id = u64::from_be_bytes(buf[0..8].try_into().ok()?);
    let file_id = u64::from_be_bytes(buf[8..16].try_into().ok()?);
    let block_index = u64::from_be_bytes(buf[16..24].try_into().ok()?);
    let block_size = u64::from_be_bytes(buf[24..32].try_into().ok()?);
    let mut checksum = [0u8; 12];
    checksum.copy_from_slice(&buf[32..44]);
    Some(BlockHeader {
        session_id,
        file_id,
        block_index,
        block_size,
        checksum,
    })
}

pub fn compute_block_checksum(data: &[u8], mode: HashMode) -> [u8; 12] {
    let mut out = [0u8; 12];
    match mode {
        HashMode::Crc32 => {
            let crc = crc32fast::hash(data);
            out[0..4].copy_from_slice(&crc.to_be_bytes());
        }
        HashMode::Sha256 => {
            let digest = Sha256::digest(data);
            out.copy_from_slice(&digest[0..12]);
        }
        HashMode::Turbo => {}
    }
    out
}

pub fn write_json_frame<W: Write>(
    writer: &mut W,
    msg_type: u16,
    session_id: u64,
    payload: &Value,
) -> io::Result<()> {
    let bytes = serde_json::to_vec(payload)
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
    let hdr = encode_header(msg_type, session_id, bytes.len() as u64);
    writer.write_all(&hdr)?;
    writer.write_all(&bytes)?;
    writer.flush()
}

pub fn read_frame<R: Read>(reader: &mut R) -> io::Result<(FrameHeader, Vec<u8>)> {
    let mut hdr_buf = [0u8; HEADER_SIZE];
    reader.read_exact(&mut hdr_buf)?;
    let hdr = decode_header(&hdr_buf)
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "Invalid TSHR frame header"))?;
    if hdr.payload_len > 64 * 1024 * 1024 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "Frame payload exceeds maximum limit",
        ));
    }
    let mut payload = vec![0u8; hdr.payload_len as usize];
    if !payload.is_empty() {
        reader.read_exact(&mut payload)?;
    }
    Ok((hdr, payload))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn header_roundtrip() {
        let encoded = encode_header(MSG_MANIFEST, 998877, 1048576);
        let decoded = decode_header(&encoded).expect("valid header");
        assert_eq!(decoded.version, PROTOCOL_VERSION);
        assert_eq!(decoded.msg_type, MSG_MANIFEST);
        assert_eq!(decoded.session_id, 998877);
        assert_eq!(decoded.payload_len, 1048576);
    }

    #[test]
    fn block_header_roundtrip() {
        let chk = compute_block_checksum(b"TShare Wire Protocol Test", HashMode::Sha256);
        let orig = BlockHeader {
            session_id: 123456,
            file_id: 7,
            block_index: 42,
            block_size: 4096,
            checksum: chk,
        };
        let encoded = encode_block_header(&orig);
        let decoded = decode_block_header(&encoded).expect("valid block header");
        assert_eq!(decoded, orig);
    }

    #[test]
    fn crc32_is_deterministic() {
        let a = compute_block_checksum(b"Hello TShare", HashMode::Crc32);
        let b = compute_block_checksum(b"Hello TShare", HashMode::Crc32);
        assert_eq!(a, b);
        assert_ne!(a, [0u8; 12]);
    }
}
