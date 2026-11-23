//! Minimal GGUF header reader: walks the metadata key/value section only
//! (never the tensor data) to answer "does this file embed a chat template?".
//!
//! Format (GGUF v2/v3, little-endian):
//!   magic "GGUF" | version u32 | tensor_count u64 | kv_count u64 | kv pairs...
//!   kv pair = key (u64 len + utf8) | value_type u32 | value
//!
//! Any read error, unknown type, or absurd size -> `None` ("unknown"), never a panic.

use std::fs::File;
use std::io::{self, BufReader, Read, Seek};
use std::path::Path;

const MAGIC: &[u8; 4] = b"GGUF";
const CHAT_TEMPLATE_KEY: &str = "tokenizer.chat_template";

// Sanity limits so a corrupt or hostile file can't make us loop or allocate forever.
const MAX_KV: u64 = 100_000;
const MAX_KEY_LEN: u64 = 64 * 1024;
const MAX_ARRAY_LEN: u64 = 50_000_000;

/// `Some(true)` = template found, `Some(false)` = header read fully, no template,
/// `None` = not a readable GGUF v2/v3 file.
pub fn has_chat_template(path: &Path) -> Option<bool> {
    let file = File::open(path).ok()?;
    let mut r = BufReader::with_capacity(256 * 1024, file);
    read_header(&mut r).ok().flatten()
}

fn read_header<R: Read + Seek>(r: &mut R) -> io::Result<Option<bool>> {
    let mut magic = [0u8; 4];
    r.read_exact(&mut magic)?;
    if &magic != MAGIC {
        return Ok(None);
    }
    let version = read_u32(r)?;
    if !(2..=3).contains(&version) {
        return Ok(None); // v1 used 32-bit counts; not worth supporting
    }
    let _tensor_count = read_u64(r)?;
    let kv_count = read_u64(r)?;
    if kv_count > MAX_KV {
        return Ok(None);
    }

    for _ in 0..kv_count {
        let key = read_key(r)?;
        let value_type = read_u32(r)?;
        // Covers "tokenizer.chat_template" and named ones like "tokenizer.chat_template.tool_use".
        if key == CHAT_TEMPLATE_KEY || key.starts_with("tokenizer.chat_template.") {
            return Ok(Some(true));
        }
        if !skip_value(r, value_type)? {
            return Ok(None);
        }
    }
    Ok(Some(false))
}

/// Skips one value. Returns false on an unknown type.
fn skip_value<R: Read + Seek>(r: &mut R, value_type: u32) -> io::Result<bool> {
    if let Some(size) = fixed_size(value_type) {
        r.seek_relative(size as i64)?;
        return Ok(true);
    }
    match value_type {
        8 => {
            let len = read_u64(r)?;
            skip_bytes(r, len)?;
            Ok(true)
        }
        9 => {
            let elem_type = read_u32(r)?;
            let count = read_u64(r)?;
            if count > MAX_ARRAY_LEN {
                return Ok(false);
            }
            if let Some(size) = fixed_size(elem_type) {
                skip_bytes(r, count.saturating_mul(size))?;
                return Ok(true);
            }
            for _ in 0..count {
                if !skip_value(r, elem_type)? {
                    return Ok(false);
                }
            }
            Ok(true)
        }
        _ => Ok(false),
    }
}

fn fixed_size(value_type: u32) -> Option<u64> {
    match value_type {
        0 | 1 | 7 => Some(1), // u8, i8, bool
        2 | 3 => Some(2),     // u16, i16
        4..=6 => Some(4),     // u32, i32, f32
        10..=12 => Some(8),   // u64, i64, f64
        _ => None,
    }
}

fn skip_bytes<R: Seek>(r: &mut R, n: u64) -> io::Result<()> {
    let n = i64::try_from(n).map_err(|_| io::Error::other("length too large"))?;
    r.seek_relative(n)
}

fn read_key<R: Read>(r: &mut R) -> io::Result<String> {
    let len = read_u64(r)?;
    if len > MAX_KEY_LEN {
        return Err(io::Error::other("key too long"));
    }
    let mut buf = vec![0u8; len as usize];
    r.read_exact(&mut buf)?;
    Ok(String::from_utf8_lossy(&buf).into_owned())
}

fn read_u32<R: Read>(r: &mut R) -> io::Result<u32> {
    let mut b = [0u8; 4];
    r.read_exact(&mut b)?;
    Ok(u32::from_le_bytes(b))
}

fn read_u64<R: Read>(r: &mut R) -> io::Result<u64> {
    let mut b = [0u8; 8];
    r.read_exact(&mut b)?;
    Ok(u64::from_le_bytes(b))
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use std::io::Cursor;

    /// Builds a tiny GGUF header: a u32, a big string array (like a vocab), then optionally a template.
    pub(crate) fn fake_gguf(with_template: bool) -> Vec<u8> {
        fn s(out: &mut Vec<u8>, v: &str) {
            out.extend((v.len() as u64).to_le_bytes());
            out.extend(v.as_bytes());
        }
        let mut b = Vec::new();
        b.extend(MAGIC);
        b.extend(3u32.to_le_bytes());
        b.extend(0u64.to_le_bytes()); // tensors
        b.extend((if with_template { 4u64 } else { 3 }).to_le_bytes());

        s(&mut b, "general.architecture");
        b.extend(8u32.to_le_bytes());
        s(&mut b, "llama");

        s(&mut b, "llama.context_length");
        b.extend(4u32.to_le_bytes());
        b.extend(8192u32.to_le_bytes());

        s(&mut b, "tokenizer.ggml.tokens");
        b.extend(9u32.to_le_bytes());
        b.extend(8u32.to_le_bytes());
        b.extend(3u64.to_le_bytes());
        for t in ["<s>", "</s>", "hello"] {
            s(&mut b, t);
        }

        if with_template {
            s(&mut b, CHAT_TEMPLATE_KEY);
            b.extend(8u32.to_le_bytes());
            s(&mut b, "{% for m in messages %}{{ m.content }}{% endfor %}");
        }
        b
    }

    #[test]
    fn finds_template() {
        assert_eq!(
            read_header(&mut Cursor::new(fake_gguf(true))).unwrap(),
            Some(true)
        );
    }

    #[test]
    fn reports_missing_template() {
        assert_eq!(
            read_header(&mut Cursor::new(fake_gguf(false))).unwrap(),
            Some(false)
        );
    }

    #[test]
    fn not_gguf_or_truncated_is_unknown_not_panic() {
        assert_eq!(
            read_header(&mut Cursor::new(b"NOPE1234".to_vec())).unwrap(),
            None
        );
        let mut cut = fake_gguf(true);
        cut.truncate(40);
        assert!(read_header(&mut Cursor::new(cut)).ok().flatten().is_none());
        assert!(read_header(&mut Cursor::new(Vec::new())).is_err());
    }

    /// Real-file check (skipped by default). Point it at a folder of .gguf files:
    ///   LLAMASERVE_GGUF_DIR=/path/to/models cargo test real_files -- --ignored --nocapture
    #[test]
    #[ignore]
    fn real_files() {
        let dir = std::env::var("LLAMASERVE_GGUF_DIR").expect("set LLAMASERVE_GGUF_DIR");
        for entry in std::fs::read_dir(dir).unwrap().flatten() {
            let p = entry.path();
            if p.extension().is_some_and(|e| e == "gguf") {
                println!(
                    "{:?} -> {:?}",
                    p.file_name().unwrap(),
                    has_chat_template(&p)
                );
            }
        }
    }
}
