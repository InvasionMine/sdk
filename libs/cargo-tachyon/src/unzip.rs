//! Files by their names, and zip files, which jars are. Every size and checksum is checked: a jar may come from anywhere.

use std::collections::BTreeMap;
use std::io::Read;

/// Files by their paths, with `/`.
pub type Files = BTreeMap<String, Vec<u8>>;

/// The largest file that is read, and all that may be inside of it.
pub const MAX_PACKED: u64 = 128 << 20;
const MAX_UNPACKED: u64 = 512 << 20;

const LOCAL_HEADER: u32 = 0x0403_4B50;
const DIRECTORY_ENTRY: u32 = 0x0201_4B50;
const END_OF_DIRECTORY: u32 = 0x0605_4B50;
const CUT: &str = "not a readable zip file: cut short";

/// A name every system can keep: a plain relative path, without what Windows gives a meaning to.
pub fn is_safe_name(name: &str) -> bool {
    let device = |stem: &str| {
        let stem = stem.to_ascii_lowercase();
        let port = stem.strip_prefix("com").or(stem.strip_prefix("lpt"));
        matches!(stem.as_str(), "con" | "prn" | "aux" | "nul")
            || port.is_some_and(|n| n.len() == 1 && n.as_bytes()[0].is_ascii_digit())
    };
    name.len() <= 200
        && !name.contains(['\\', ':', '<', '>', '"', '|', '?', '*'])
        && !name.chars().any(char::is_control)
        && name.split('/').all(|part| {
            let stem = part.split('.').next().unwrap_or_default();
            !part.is_empty() && !part.ends_with(['.', ' ']) && !device(stem)
        })
}

fn piece(data: &[u8], at: usize, length: usize) -> Result<&[u8], String> {
    let end = at.checked_add(length);
    end.and_then(|end| data.get(at..end))
        .ok_or_else(|| CUT.to_owned())
}

fn u16_at(data: &[u8], at: usize) -> Result<usize, String> {
    piece(data, at, 2).map(|b| usize::from(u16::from_le_bytes([b[0], b[1]])))
}

fn u32_at(data: &[u8], at: usize) -> Result<u32, String> {
    piece(data, at, 4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
}

/// The files of a zip. Their names are as they stand there and may lead anywhere: do not write to them
/// unchecked. Of two files with one name the last counts.
pub fn unzip(packed: &[u8]) -> Result<Files, String> {
    if packed.len() as u64 > MAX_PACKED {
        return Err("over 128 MiB packed".to_owned());
    }
    // The end of the directory is followed by a comment of up to 64 KiB.
    let last = packed.len().checked_sub(22).ok_or(CUT)?;
    let end = (last.saturating_sub(0xFFFF)..=last)
        .rev()
        .find(|&at| u32_at(packed, at) == Ok(END_OF_DIRECTORY))
        .ok_or("not a readable zip file: no directory")?;
    let count = u16_at(packed, end + 10)?;
    let mut at = u32_at(packed, end + 16)? as usize;
    let mut files = Files::new();
    let mut left = MAX_UNPACKED;
    for _ in 0..count {
        let entry = piece(packed, at, 46)?;
        if u32_at(entry, 0)? != DIRECTORY_ENTRY {
            return Err("not a readable zip file: broken directory".to_owned());
        }
        let (flags, method) = (u16_at(entry, 8)?, u16_at(entry, 10)?);
        let (sum, size) = (u32_at(entry, 16)?, u64::from(u32_at(entry, 24)?));
        let packed_size = u32_at(entry, 20)? as usize;
        let name_length = u16_at(entry, 28)?;
        let header = u32_at(entry, 42)? as usize;
        let name = String::from_utf8_lossy(piece(packed, at + 46, name_length)?).into_owned();
        at += 46 + name_length + u16_at(entry, 30)? + u16_at(entry, 32)?;
        if name.ends_with('/') && size == 0 {
            continue;
        }
        let broken = || format!("`{name}` in the file is broken");
        if flags & 1 != 0 || u32_at(packed, header)? != LOCAL_HEADER {
            return Err(broken());
        }
        left = left.checked_sub(size).ok_or("over 512 MiB unpacked")?;
        let body = header + 30 + u16_at(packed, header + 26)? + u16_at(packed, header + 28)?;
        let body = piece(packed, body, packed_size).map_err(|_| broken())?;
        let data = match method {
            0 => body.to_vec(),
            8 => {
                // One byte over the promised size is enough to see that it lies.
                let mut out = Vec::new();
                let inflate = flate2::read::DeflateDecoder::new(body);
                let read = inflate.take(size + 1).read_to_end(&mut out);
                read.map_err(|_| broken())?;
                out
            }
            _ => {
                return Err(format!("`{name}` uses a compression other than deflate"));
            }
        };
        let mut crc = flate2::Crc::new();
        crc.update(&data);
        if data.len() as u64 != size || crc.sum() != sum {
            return Err(broken());
        }
        files.insert(name, data);
    }
    Ok(files)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `a.txt` with `hello`, not compressed.
    fn small() -> Vec<u8> {
        let mut crc = flate2::Crc::new();
        crc.update(b"hello");
        let mut common = vec![10, 0, 0, 0, 0, 0, 0, 0, 0, 0];
        common.extend(crc.sum().to_le_bytes());
        common.extend([5, 0, 0, 0, 5, 0, 0, 0, 5, 0, 0, 0]);
        let mut zip = b"PK\x03\x04".to_vec();
        zip.extend(&common);
        zip.extend(b"a.txthello");
        let start = zip.len() as u32;
        zip.extend(b"PK\x01\x02\x0a\x00");
        zip.extend(&common);
        zip.extend([0; 14]);
        zip.extend(b"a.txt");
        let size = zip.len() as u32 - start;
        zip.extend(b"PK\x05\x06\0\0\0\0\x01\0\x01\0");
        zip.extend(size.to_le_bytes());
        zip.extend(start.to_le_bytes());
        zip.extend([0; 2]);
        zip
    }

    #[test]
    fn reads_what_is_whole_and_refuses_the_rest() {
        let zip = small();
        let files = unzip(&zip).unwrap();
        assert_eq!(files, Files::from([("a.txt".into(), b"hello".to_vec())]));
        for cut in 0..zip.len() {
            assert!(unzip(&zip[..cut]).is_err(), "cut at {cut}");
        }
        for at in 0..zip.len() {
            let mut bad = zip.clone();
            bad[at] ^= 0x55;
            let _ = unzip(&bad);
        }
        let mut changed = zip;
        changed[35] = b'j';
        assert!(unzip(&changed).unwrap_err().contains("a.txt"));
    }
}
