//! Decompression for module data blocks: ZIP (zlib), GZIP and LZSS.
//! BZIP2 and XZ are declared by some modules and are not supported yet.

use std::io::Read;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Compression {
    Lzss,
    Zip,
    Gzip,
    Bzip2,
    Xz,
}

impl Compression {
    #[must_use]
    pub fn from_name(name: &str) -> Option<Compression> {
        match name.to_ascii_uppercase().as_str() {
            "LZSS" => Some(Compression::Lzss),
            "ZIP" => Some(Compression::Zip),
            "GZIP" => Some(Compression::Gzip),
            "BZIP2" => Some(Compression::Bzip2),
            "XZ" => Some(Compression::Xz),
            _ => None,
        }
    }

    /// Decompress one block. `expected` is the uncompressed size from the block index, when known.
    pub fn uncompress(self, data: &[u8], expected: Option<usize>) -> Result<Vec<u8>, String> {
        match self {
            Compression::Zip => {
                let mut out = Vec::with_capacity(expected.unwrap_or(data.len() * 4));
                flate2::read::ZlibDecoder::new(data)
                    .read_to_end(&mut out)
                    .map_err(|e| e.to_string())?;
                Ok(out)
            }
            Compression::Gzip => {
                let mut out = Vec::with_capacity(expected.unwrap_or(data.len() * 4));
                flate2::read::GzDecoder::new(data)
                    .read_to_end(&mut out)
                    .map_err(|e| e.to_string())?;
                Ok(out)
            }
            Compression::Lzss => Ok(lzss_uncompress(data, expected.unwrap_or(4096))),
            Compression::Bzip2 => Err("BZIP2 compression is not supported yet".into()),
            Compression::Xz => Err("XZ compression is not supported yet".into()),
        }
    }
}

const RING_SIZE: usize = 4096;
const RING_WRAP: usize = RING_SIZE - 1;
const MAX_STORE_LENGTH: usize = 18;
const THRESHOLD: usize = 3;

/// Port of `JSword`'s `LZSS.uncompress`. Stops quietly at the end of the input, as `JSword` does.
#[expect(
    clippy::indexing_slicing,
    reason = "every index into the ring is masked by RING_WRAP, which is inside it"
)]
fn lzss_uncompress(input: &[u8], expected: usize) -> Vec<u8> {
    let mut out = Vec::with_capacity(expected);
    let mut ring = [b' '; RING_SIZE + MAX_STORE_LENGTH - 1];
    let mut r = RING_SIZE - MAX_STORE_LENGTH;
    let mut i = 0usize;
    let mut flags = 0u8;
    let mut flag_count = 0;
    loop {
        if flag_count > 0 {
            flags >>= 1;
            flag_count -= 1;
        } else {
            let Some(&b) = input.get(i) else { break };
            i += 1;
            flags = b;
            flag_count = 7;
        }
        if flags & 1 != 0 {
            let Some(&c) = input.get(i) else { break };
            i += 1;
            out.push(c);
            ring[r] = c;
            r = (r + 1) & RING_WRAP;
        } else {
            let Some(&[c0, c1]) = input.get(i..).and_then(<[u8]>::first_chunk) else {
                break;
            };
            let (c0, c1) = (usize::from(c0), usize::from(c1));
            i += 2;
            let pos = c0 | ((c1 & 0xF0) << 4);
            let len = (c1 & 0x0F) + THRESHOLD;
            for k in 0..len {
                let c = ring[(pos + k) & RING_WRAP];
                ring[r] = c;
                r = (r + 1) & RING_WRAP;
                out.push(c);
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    #![expect(
        clippy::cast_possible_truncation,
        reason = "a test encoder that keeps the low bytes on purpose"
    )]

    use super::*;

    #[test]
    fn zip_round_trip() {
        use flate2::{write::ZlibEncoder, Compression as C};
        use std::io::Write;
        let mut e = ZlibEncoder::new(Vec::new(), C::default());
        e.write_all(b"In the beginning").unwrap();
        let z = e.finish().unwrap();
        assert_eq!(
            Compression::Zip.uncompress(&z, Some(16)).unwrap(),
            b"In the beginning"
        );
    }

    #[test]
    fn lzss_literals_and_a_match() {
        // flags 0b0000_0111: three literals "abc", then a back reference
        // (ring is pre-filled with spaces; position 4078 is the start, so a reference to
        // 4078 with length 3 copies "abc")
        let pos = RING_SIZE - MAX_STORE_LENGTH;
        let mut data = vec![0b0000_0111, b'a', b'b', b'c'];
        data.push((pos & 0xFF) as u8);
        data.push(((pos >> 4) & 0xF0) as u8); // length = 0 + THRESHOLD = 3
        assert_eq!(
            Compression::Lzss.uncompress(&data, None).unwrap(),
            b"abcabc"
        );
    }

    #[test]
    fn unsupported_kinds_say_so() {
        assert!(Compression::Xz
            .uncompress(b"", None)
            .unwrap_err()
            .contains("not supported"));
    }
}
