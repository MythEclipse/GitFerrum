use std::io::{Read, Write};
use std::path::Path;

use flate2::Compression;
use flate2::read::ZlibDecoder;
use flate2::write::ZlibEncoder;
use sha1::{Digest, Sha1};

use crate::git::error::GitError;

/// What one `repack` pass produced.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct RepackReport {
    pub objects: usize,
    pub loose_removed: usize,
    pub pack_name: Option<String>,
    pub pack_bytes: u64,
}

struct LooseObject {
    id: [u8; 20],
    hex: String,
    kind: u8,
    data: Vec<u8>,
}

struct PackOutput {
    bytes: Vec<u8>,
    checksum: [u8; 20],
    offsets: Vec<u64>,
    checksums: Vec<u32>,
}

/// Packs every loose object of the repository (reachable or not) into one new pack file with a
/// version 2 pack index, then deletes those loose object files. Loose objects are written as
/// non-delta entries, so every Git client can read the pack.
pub fn repack(repo: &gix::Repository) -> Result<RepackReport, GitError> {
    let objects_dir = repo.path().join("objects");
    let loose = read_loose(&objects_dir)?;
    if loose.is_empty() {
        return Ok(RepackReport::default());
    }
    let pack = build_pack(&loose);
    let pack_name = format!("pack-{}", hex(&pack.checksum));
    let pack_dir = objects_dir.join("pack");
    std::fs::create_dir_all(&pack_dir)?;
    write_atomic(&pack_dir.join(format!("{pack_name}.pack")), &pack.bytes)?;
    let index = build_index(&loose, &pack);
    write_atomic(&pack_dir.join(format!("{pack_name}.idx")), &index)?;

    // Only delete loose files once a fresh handle can read every packed object.
    let fresh = gix::open(repo.path())?;
    for object in &loose {
        let id = gix::ObjectId::from_bytes_or_panic(&object.id);
        if fresh.find_object(id).is_err() {
            return Err(GitError::invalid("the new pack could not be verified"));
        }
    }
    let mut loose_removed = 0;
    for object in &loose {
        let path = objects_dir.join(&object.hex[..2]).join(&object.hex[2..]);
        if std::fs::remove_file(path).is_ok() {
            loose_removed += 1;
        }
    }

    Ok(RepackReport {
        objects: loose.len(),
        loose_removed,
        pack_bytes: pack.bytes.len() as u64,
        pack_name: Some(pack_name),
    })
}

fn read_loose(objects_dir: &Path) -> Result<Vec<LooseObject>, GitError> {
    let mut objects = Vec::new();
    for entry in std::fs::read_dir(objects_dir)? {
        let entry = entry?;
        let dir_name = entry.file_name().to_string_lossy().to_string();
        if dir_name.len() != 2 || !dir_name.bytes().all(|byte| byte.is_ascii_hexdigit()) || !entry.file_type()?.is_dir()
        {
            continue;
        }
        for file in std::fs::read_dir(entry.path())? {
            let file = file?;
            let rest = file.file_name().to_string_lossy().to_string();
            if rest.len() != 38 {
                continue;
            }
            let hex = format!("{dir_name}{rest}");
            let Some(id) = parse_hex(&hex) else {
                continue;
            };
            let compressed = std::fs::read(file.path())?;
            let mut decoder = ZlibDecoder::new(&compressed[..]);
            let mut raw = Vec::new();
            decoder.read_to_end(&mut raw)?;
            let Some(header_end) = raw.iter().position(|byte| *byte == 0) else {
                return Err(GitError::invalid(format!("malformed loose object {hex}")));
            };
            let header = String::from_utf8_lossy(&raw[..header_end]).to_string();
            let kind = match header.split(' ').next().unwrap_or_default() {
                "commit" => 1,
                "tree" => 2,
                "blob" => 3,
                "tag" => 4,
                _ => return Err(GitError::invalid(format!("unknown loose object type in {hex}"))),
            };
            objects.push(LooseObject {
                id,
                hex,
                kind,
                data: raw[header_end + 1..].to_vec(),
            });
        }
    }
    objects.sort_by_key(|object| object.id);

    Ok(objects)
}

fn build_pack(objects: &[LooseObject]) -> PackOutput {
    let mut bytes = Vec::new();
    bytes.extend_from_slice(b"PACK");
    bytes.extend_from_slice(&2u32.to_be_bytes());
    bytes.extend_from_slice(&(objects.len() as u32).to_be_bytes());
    let mut offsets = Vec::with_capacity(objects.len());
    let mut checksums = Vec::with_capacity(objects.len());
    for object in objects {
        let start = bytes.len();
        offsets.push(start as u64);
        encode_entry_header(object.kind, object.data.len() as u64, &mut bytes);
        let mut encoder = ZlibEncoder::new(Vec::new(), Compression::default());
        encoder.write_all(&object.data).expect("in-memory write");
        bytes.extend_from_slice(&encoder.finish().expect("in-memory compression"));
        checksums.push(crc32fast::hash(&bytes[start..]));
    }
    let checksum: [u8; 20] = Sha1::digest(&bytes).into();
    bytes.extend_from_slice(&checksum);

    PackOutput {
        bytes,
        checksum,
        offsets,
        checksums,
    }
}

fn encode_entry_header(kind: u8, size: u64, out: &mut Vec<u8>) {
    let mut remaining = size;
    let mut byte = (kind << 4) | (remaining & 0x0f) as u8;
    remaining >>= 4;
    while remaining > 0 {
        out.push(byte | 0x80);
        byte = (remaining & 0x7f) as u8;
        remaining >>= 7;
    }
    out.push(byte);
}

fn build_index(objects: &[LooseObject], pack: &PackOutput) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(&[0xff, b't', b'O', b'c']);
    out.extend_from_slice(&2u32.to_be_bytes());
    let mut fanout = [0u32; 256];
    for object in objects {
        fanout[object.id[0] as usize] += 1;
    }
    let mut running = 0u32;
    for count in &mut fanout {
        running += *count;
        *count = running;
        out.extend_from_slice(&count.to_be_bytes());
    }
    for object in objects {
        out.extend_from_slice(&object.id);
    }
    for checksum in &pack.checksums {
        out.extend_from_slice(&checksum.to_be_bytes());
    }
    let mut large = Vec::new();
    for offset in &pack.offsets {
        if *offset <= 0x7fff_ffff {
            out.extend_from_slice(&(*offset as u32).to_be_bytes());
        } else {
            let index = (large.len() / 8) as u32;
            out.extend_from_slice(&(0x8000_0000 | index).to_be_bytes());
            large.extend_from_slice(&offset.to_be_bytes());
        }
    }
    out.extend_from_slice(&large);
    out.extend_from_slice(&pack.checksum);
    let index_checksum: [u8; 20] = Sha1::digest(&out).into();
    out.extend_from_slice(&index_checksum);

    out
}

fn write_atomic(path: &Path, bytes: &[u8]) -> Result<(), GitError> {
    let tmp = path.with_extension("tmp");
    std::fs::write(&tmp, bytes)?;
    std::fs::rename(tmp, path)?;

    Ok(())
}

fn parse_hex(text: &str) -> Option<[u8; 20]> {
    if text.len() != 40 {
        return None;
    }
    let mut out = [0u8; 20];
    for (index, slot) in out.iter_mut().enumerate() {
        *slot = u8::from_str_radix(&text[index * 2..index * 2 + 2], 16).ok()?;
    }
    Some(out)
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}
