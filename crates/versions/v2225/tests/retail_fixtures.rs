//! Decodes captured protocol 2225 packets and checks each re-encodes to the same bytes.
//!
//! Each fixture is one raw batch: `0xfe`, a varint entry length, then the packet header and body.
//! The fixtures come from Nexus Client's protocol crate; several are live server captures.

#![cfg(feature = "version")]

use std::io::Cursor;
use std::path::Path;

use nexus_protocol_codec::{PacketHeader, Packets, ProtoCodec, ProtoCodecVAR};
use nexus_protocol_v2225::V2225;

/// Splits a single-entry batch into its packet entry bytes.
fn entry(batch: &[u8]) -> Result<&[u8], String> {
    let rest = batch.strip_prefix(&[0xfe]).ok_or("missing 0xfe batch header")?;
    let mut cursor = Cursor::new(rest);
    let len = <u32 as ProtoCodecVAR>::deserialize(&mut cursor).map_err(|e| e.to_string())? as usize;
    let start = cursor.position() as usize;
    let end = start + len;
    if end != rest.len() {
        return Err(format!("entry length {len} does not cover the batch ({} bytes)", rest.len() - start));
    }
    Ok(&rest[start..end])
}

fn check(entry: &[u8]) -> Result<(), String> {
    let mut cursor = Cursor::new(entry);
    let (packet, header) = V2225::deserialize(&mut cursor).map_err(|e| format!("decode: {e}"))?;
    let used = cursor.position() as usize;
    if used != entry.len() {
        return Err(format!("decode left {} of {} bytes unread", entry.len() - used, entry.len()));
    }
    let mut encoded = Vec::new();
    packet.serialize(&header, &mut encoded).map_err(|e| format!("encode: {e}"))?;
    if encoded != entry {
        let at = encoded.iter().zip(entry).position(|(a, b)| a != b).unwrap_or(encoded.len().min(entry.len()));
        return Err(format!("re-encode differs at byte {at} (got {} bytes, want {})", encoded.len(), entry.len()));
    }
    Ok(())
}

#[test]
fn retail_fixtures_round_trip() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    let mut names: Vec<_> = std::fs::read_dir(&dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "bin"))
        .collect();
    names.sort();
    assert!(!names.is_empty(), "no fixtures in {}", dir.display());

    let mut failures = Vec::new();
    for path in &names {
        let bytes = std::fs::read(path).unwrap();
        let name = path.file_name().unwrap().to_string_lossy();
        let result = entry(&bytes).and_then(|e| {
            let id = PacketHeader::deserialize(&mut Cursor::new(e)).map(|h| h.packet_id).unwrap_or(u16::MAX);
            check(e).map_err(|err| format!("packet id {id}: {err}"))
        });
        if let Err(err) = result {
            failures.push(format!("{name}: {err}"));
        }
    }
    assert!(
        failures.is_empty(),
        "{} of {} fixtures failed:\n{}",
        failures.len(),
        names.len(),
        failures.join("\n")
    );
}
