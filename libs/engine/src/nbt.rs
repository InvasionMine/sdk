//! NBT (Named Binary Tag), the binary format of the game's saves and of some packet fields:
//! big-endian numbers, strings in Java's modified UTF-8, a compound at the root of a file.
//! Compression (gzip, zlib) is the caller's business.
//!
//! Reading follows 26.3's limits: at most [`MAX_DEPTH`] nested compounds and lists, and an
//! optional memory budget charged per tag the way the game estimates tag sizes (see
//! [`NETWORK_QUOTA`]). Files are read without a budget, like the game reads region chunks,
//! player data and `level.dat`.

use hashbrown::HashMap;
use thiserror::Error;

/// Most compounds and lists that may be open at once while reading.
pub const MAX_DEPTH: usize = 512;

/// The budget the game gives NBT read from a packet by default: 2 MiB of estimated tag size.
pub const NETWORK_QUOTA: u64 = 2 * 1024 * 1024;

/// The budget for files the game reads with an explicit cap (100 MiB of estimated tag size).
pub const UNCOMPRESSED_QUOTA: u64 = 100 * 1024 * 1024;

/// The table is that of the standard library with a quicker hash: a save makes one of forty keys
/// for every mob on the game thread. The hash still starts from a number of its own in every
/// process, for compounds also come from clients.
pub type Compound = HashMap<String, Tag>;

#[derive(Debug, Clone, PartialEq)]
pub enum Tag {
    Byte(i8),
    Short(i16),
    Int(i32),
    Long(i64),
    Float(f32),
    Double(f64),
    ByteArray(Vec<u8>),
    String(String),
    List(Vec<Tag>),
    Compound(Compound),
    IntArray(Vec<i32>),
    LongArray(Vec<i64>),
}

#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum NbtError {
    #[error("unexpected end of data")]
    Eof,
    #[error("unknown tag type {0}")]
    UnknownTag(u8),
    #[error("negative length {0}")]
    NegativeLength(i32),
    #[error("nesting is deeper than 512 levels")]
    TooDeep,
    #[error("the root tag must be a compound, found type {0}")]
    RootNotCompound(u8),
    #[error("invalid modified UTF-8 string")]
    BadString,
    #[error("string of {0} bytes does not fit into NBT")]
    StringTooLong(usize),
    #[error("list mixes tag types")]
    MixedList,
    #[error("a non-empty list has no element type")]
    UntypedList,
    #[error("NBT is larger than the budget of {0} bytes")]
    OverQuota(u64),
}

impl Tag {
    /// Type id on the wire.
    pub fn type_id(&self) -> u8 {
        match self {
            Tag::Byte(_) => 1,
            Tag::Short(_) => 2,
            Tag::Int(_) => 3,
            Tag::Long(_) => 4,
            Tag::Float(_) => 5,
            Tag::Double(_) => 6,
            Tag::ByteArray(_) => 7,
            Tag::String(_) => 8,
            Tag::List(_) => 9,
            Tag::Compound(_) => 10,
            Tag::IntArray(_) => 11,
            Tag::LongArray(_) => 12,
        }
    }

    /// Any integer tag that fits into `i32`.
    pub fn as_i32(&self) -> Option<i32> {
        match *self {
            Tag::Byte(v) => Some(v.into()),
            Tag::Short(v) => Some(v.into()),
            Tag::Int(v) => Some(v),
            Tag::Long(v) => i32::try_from(v).ok(),
            _ => None,
        }
    }

    pub fn as_i64(&self) -> Option<i64> {
        match *self {
            Tag::Long(v) => Some(v),
            _ => self.as_i32().map(i64::from),
        }
    }

    pub fn as_f64(&self) -> Option<f64> {
        match *self {
            Tag::Float(v) => Some(v.into()),
            Tag::Double(v) => Some(v),
            _ => self.as_i64().map(|v| v as f64),
        }
    }

    pub fn as_str(&self) -> Option<&str> {
        match self {
            Tag::String(v) => Some(v),
            _ => None,
        }
    }

    pub fn as_compound(&self) -> Option<&Compound> {
        match self {
            Tag::Compound(v) => Some(v),
            _ => None,
        }
    }

    pub fn as_list(&self) -> Option<&[Tag]> {
        match self {
            Tag::List(v) => Some(v),
            _ => None,
        }
    }

    pub fn as_byte_array(&self) -> Option<&[u8]> {
        match self {
            Tag::ByteArray(v) => Some(v),
            _ => None,
        }
    }

    pub fn as_int_array(&self) -> Option<&[i32]> {
        match self {
            Tag::IntArray(v) => Some(v),
            _ => None,
        }
    }

    pub fn as_long_array(&self) -> Option<&[i64]> {
        match self {
            Tag::LongArray(v) => Some(v),
            _ => None,
        }
    }
}

/// Parses an uncompressed NBT file and returns the root name and compound, without a size
/// budget. The game ignores the root name; it is returned for tools that show it. Bytes after the
/// root compound are ignored, as some writers pad their files.
pub fn from_bytes(data: &[u8]) -> Result<(String, Compound), NbtError> {
    from_bytes_with_quota(data, u64::MAX)
}

/// [`from_bytes`] with a budget of estimated tag size, such as [`UNCOMPRESSED_QUOTA`].
pub fn from_bytes_with_quota(data: &[u8], quota: u64) -> Result<(String, Compound), NbtError> {
    let mut reader = Reader::new(data, quota);
    let kind = reader.u8()?;
    if kind != 10 {
        return Err(NbtError::RootNotCompound(kind));
    }
    // The root name is not charged to the budget: the game skips it unread.
    let name = reader.string()?;
    let root = reader.compound()?;
    Ok((name, root))
}

/// Serializes a root compound into an uncompressed NBT file. The game names its roots `""`.
/// Like the game's file writer, a string too long for modified UTF-8 (over 65535 bytes) is
/// written as an empty string instead of failing the whole file.
pub fn to_bytes(name: &str, root: &Compound) -> Result<Vec<u8>, NbtError> {
    let mut writer = Writer {
        out: vec![10],
        lossy_strings: true,
    };
    writer.string(name)?;
    writer.compound(root)?;
    Ok(writer.out)
}

/// Appends a tag in the network form used since protocol 764 (1.20.2): the type byte, then the
/// payload, with no root name. Any tag type may be the root, for example a string. Unlike
/// [`to_bytes`], a string that does not fit fails the write, as in the game's packet encoder.
pub fn write_network(out: &mut Vec<u8>, tag: &Tag) -> Result<(), NbtError> {
    let mut writer = Writer {
        out: std::mem::take(out),
        lossy_strings: false,
    };
    writer.out.push(tag.type_id());
    let result = writer.payload(tag);
    *out = writer.out;
    result
}

/// Reads one tag in network form from the front of `data`, without a size budget (the game's
/// "trusted" tag codecs). Returns the tag, or `None` for a lone End tag (how the protocol marks
/// an absent value), and the number of bytes consumed.
pub fn read_network(data: &[u8]) -> Result<(Option<Tag>, usize), NbtError> {
    read_network_with_quota(data, u64::MAX)
}

/// [`read_network`] with a budget of estimated tag size; the game reads most packet NBT with
/// [`NETWORK_QUOTA`].
pub fn read_network_with_quota(data: &[u8], quota: u64) -> Result<(Option<Tag>, usize), NbtError> {
    let mut reader = Reader::new(data, quota);
    let kind = reader.u8()?;
    if kind == 0 {
        return Ok((None, 1));
    }
    let tag = reader.payload(kind)?;
    Ok((Some(tag), reader.pos))
}

/// Estimated in-memory sizes the game charges per tag while reading, in bytes.
mod cost {
    pub const BYTE: u64 = 9;
    pub const SHORT: u64 = 10;
    pub const INT: u64 = 12;
    pub const LONG: u64 = 16;
    pub const FLOAT: u64 = 12;
    pub const DOUBLE: u64 = 16;
    /// Any of the three array tags, before their elements.
    pub const ARRAY: u64 = 24;
    /// A string tag, plus two bytes per UTF-16 unit.
    pub const STRING: u64 = 36;
    /// A list, plus four bytes per element slot.
    pub const LIST: u64 = 36;
    pub const COMPOUND: u64 = 48;
    /// A compound key, plus two bytes per UTF-16 unit.
    pub const KEY: u64 = 28;
    /// A compound entry with a key seen for the first time.
    pub const ENTRY: u64 = 36;
}

struct Reader<'a> {
    buf: &'a [u8],
    pos: usize,
    quota: u64,
    used: u64,
    /// Compounds and lists open right now.
    depth: usize,
}

impl<'a> Reader<'a> {
    fn new(buf: &'a [u8], quota: u64) -> Self {
        Self {
            buf,
            pos: 0,
            quota,
            used: 0,
            depth: 0,
        }
    }

    fn charge(&mut self, bytes: u64) -> Result<(), NbtError> {
        match self.used.checked_add(bytes) {
            Some(total) if total <= self.quota => {
                self.used = total;
                Ok(())
            }
            _ => Err(NbtError::OverQuota(self.quota)),
        }
    }

    fn enter(&mut self) -> Result<(), NbtError> {
        if self.depth >= MAX_DEPTH {
            return Err(NbtError::TooDeep);
        }
        self.depth += 1;
        Ok(())
    }

    fn remaining(&self) -> usize {
        self.buf.len() - self.pos
    }

    fn take(&mut self, len: usize) -> Result<&'a [u8], NbtError> {
        if self.remaining() < len {
            return Err(NbtError::Eof);
        }
        let bytes = &self.buf[self.pos..self.pos + len];
        self.pos += len;
        Ok(bytes)
    }

    fn array<const N: usize>(&mut self) -> Result<[u8; N], NbtError> {
        let mut out = [0u8; N];
        out.copy_from_slice(self.take(N)?);
        Ok(out)
    }

    fn u8(&mut self) -> Result<u8, NbtError> {
        Ok(self.array::<1>()?[0])
    }

    fn i16(&mut self) -> Result<i16, NbtError> {
        Ok(i16::from_be_bytes(self.array()?))
    }

    fn u16(&mut self) -> Result<u16, NbtError> {
        Ok(u16::from_be_bytes(self.array()?))
    }

    fn i32(&mut self) -> Result<i32, NbtError> {
        Ok(i32::from_be_bytes(self.array()?))
    }

    fn i64(&mut self) -> Result<i64, NbtError> {
        Ok(i64::from_be_bytes(self.array()?))
    }

    /// Element count of an array or list, checked against the bytes left.
    fn len(&mut self, element_size: usize) -> Result<usize, NbtError> {
        let len = self.i32()?;
        let len = usize::try_from(len).map_err(|_| NbtError::NegativeLength(len))?;
        if len.saturating_mul(element_size) > self.remaining() {
            return Err(NbtError::Eof);
        }
        Ok(len)
    }

    fn string(&mut self) -> Result<String, NbtError> {
        let len = usize::from(self.u16()?);
        decode_modified_utf8(self.take(len)?)
    }

    /// A string charged as `base` plus two bytes per UTF-16 unit, as the game sizes strings.
    fn charged_string(&mut self, base: u64) -> Result<String, NbtError> {
        let text = self.string()?;
        let units = text.encode_utf16().count() as u64;
        self.charge(base)?;
        self.charge(2 * units)?;
        Ok(text)
    }

    /// The entries of a compound, up to and including its End tag.
    fn compound(&mut self) -> Result<Compound, NbtError> {
        self.enter()?;
        self.charge(cost::COMPOUND)?;
        let mut map = HashMap::new();
        loop {
            let kind = self.u8()?;
            if kind == 0 {
                self.depth -= 1;
                return Ok(map);
            }
            let name = self.charged_string(cost::KEY)?;
            let value = self.payload(kind)?;
            // A repeated key replaces the earlier value and is charged only once.
            if map.insert(name, value).is_none() {
                self.charge(cost::ENTRY)?;
            }
        }
    }

    fn payload(&mut self, kind: u8) -> Result<Tag, NbtError> {
        Ok(match kind {
            1 => {
                self.charge(cost::BYTE)?;
                Tag::Byte(self.u8()? as i8)
            }
            2 => {
                self.charge(cost::SHORT)?;
                Tag::Short(self.i16()?)
            }
            3 => {
                self.charge(cost::INT)?;
                Tag::Int(self.i32()?)
            }
            4 => {
                self.charge(cost::LONG)?;
                Tag::Long(self.i64()?)
            }
            5 => {
                self.charge(cost::FLOAT)?;
                Tag::Float(f32::from_bits(self.i32()? as u32))
            }
            6 => {
                self.charge(cost::DOUBLE)?;
                Tag::Double(f64::from_bits(self.i64()? as u64))
            }
            8 => Tag::String(self.charged_string(cost::STRING)?),
            9 => self.list()?,
            10 => Tag::Compound(self.compound()?),
            7 | 11 | 12 => self.number_array(kind)?,
            other => return Err(NbtError::UnknownTag(other)),
        })
    }

    // Lists and arrays are read out of line: `payload` recurses once per nesting level, so its
    // frame stays small enough for 512 levels on a thread's default stack.
    #[inline(never)]
    fn list(&mut self) -> Result<Tag, NbtError> {
        self.enter()?;
        self.charge(cost::LIST)?;
        let element = self.u8()?;
        let count = self.i32()?;
        let count = usize::try_from(count).map_err(|_| NbtError::NegativeLength(count))?;
        if element == 0 && count > 0 {
            return Err(NbtError::UntypedList);
        }
        self.charge(4 * count as u64)?;
        // Every element takes at least one byte on the wire.
        if count > self.remaining() {
            return Err(NbtError::Eof);
        }
        let mut items = Vec::with_capacity(count);
        for _ in 0..count {
            items.push(match self.payload(element)? {
                // A wrapped element of a mixed list.
                Tag::Compound(mut c) if is_wrapper(&c) => c.remove("").unwrap_or(Tag::Compound(c)),
                other => other,
            });
        }
        self.depth -= 1;
        Ok(Tag::List(items))
    }

    #[inline(never)]
    fn number_array(&mut self, kind: u8) -> Result<Tag, NbtError> {
        self.charge(cost::ARRAY)?;
        let width = match kind {
            7 => 1,
            11 => 4,
            _ => 8,
        };
        let len = self.len(width)?;
        self.charge((width * len) as u64)?;
        let bytes = self.take(len * width)?;
        Ok(match kind {
            7 => Tag::ByteArray(bytes.to_vec()),
            11 => Tag::IntArray(
                bytes
                    .chunks_exact(4)
                    .map(|c| i32::from_be_bytes([c[0], c[1], c[2], c[3]]))
                    .collect(),
            ),
            _ => Tag::LongArray(
                bytes
                    .chunks_exact(8)
                    .map(|c| i64::from_be_bytes([c[0], c[1], c[2], c[3], c[4], c[5], c[6], c[7]]))
                    .collect(),
            ),
        })
    }
}

/// Java's modified UTF-8 as `DataInput.readUTF` decodes it: one to three bytes per UTF-16 unit,
/// NUL as `C0 80`, characters outside the BMP as two three-byte surrogates. Four-byte sequences
/// and stray continuation bytes are malformed. Java keeps an unpaired surrogate in its string;
/// a Rust string cannot hold one, so it becomes U+FFFD.
fn decode_modified_utf8(bytes: &[u8]) -> Result<String, NbtError> {
    // Plain UTF-8 without four-byte sequences decodes the same way in both encodings.
    if !bytes.iter().any(|&b| b >= 0xF0) {
        if let Ok(text) = std::str::from_utf8(bytes) {
            return Ok(text.to_owned());
        }
    }
    let mut units = Vec::with_capacity(bytes.len());
    let mut i = 0;
    let continuation = |i: usize| match bytes.get(i) {
        Some(&b) if b & 0xC0 == 0x80 => Ok(u16::from(b & 0x3F)),
        _ => Err(NbtError::BadString),
    };
    while i < bytes.len() {
        let b = bytes[i];
        match b >> 4 {
            0..=7 => {
                units.push(u16::from(b));
                i += 1;
            }
            12 | 13 => {
                units.push((u16::from(b & 0x1F) << 6) | continuation(i + 1)?);
                i += 2;
            }
            14 => {
                units.push(
                    (u16::from(b & 0x0F) << 12)
                        | (continuation(i + 1)? << 6)
                        | continuation(i + 2)?,
                );
                i += 3;
            }
            _ => return Err(NbtError::BadString),
        }
    }
    Ok(char::decode_utf16(units)
        .map(|c| c.unwrap_or(char::REPLACEMENT_CHARACTER))
        .collect())
}

/// Modified UTF-8 bytes of `text`, as `DataOutput.writeUTF` encodes them.
fn encode_modified_utf8(text: &str) -> Vec<u8> {
    let mut encoded = Vec::with_capacity(text.len());
    for unit in text.encode_utf16() {
        match unit {
            0x0001..=0x007F => encoded.push(unit as u8),
            0x0000 | 0x0080..=0x07FF => {
                encoded.push(0xC0 | (unit >> 6) as u8);
                encoded.push(0x80 | (unit & 0x3F) as u8);
            }
            _ => {
                encoded.push(0xE0 | (unit >> 12) as u8);
                encoded.push(0x80 | ((unit >> 6) & 0x3F) as u8);
                encoded.push(0x80 | (unit & 0x3F) as u8);
            }
        }
    }
    encoded
}

struct Writer {
    out: Vec<u8>,
    /// Files write a string that does not fit as `""`; packets fail instead.
    lossy_strings: bool,
}

impl Writer {
    fn string(&mut self, text: &str) -> Result<(), NbtError> {
        let mut encoded = encode_modified_utf8(text);
        if encoded.len() > usize::from(u16::MAX) {
            if !self.lossy_strings {
                return Err(NbtError::StringTooLong(encoded.len()));
            }
            encoded.clear();
        }
        self.out
            .extend_from_slice(&(encoded.len() as u16).to_be_bytes());
        self.out.extend_from_slice(&encoded);
        Ok(())
    }

    fn compound(&mut self, compound: &Compound) -> Result<(), NbtError> {
        // Entries go out sorted by name, so equal compounds always give equal bytes. (The game
        // writes them in hash order; no reader depends on the order.)
        let mut entries: Vec<(&String, &Tag)> = compound.iter().collect();
        entries.sort_unstable_by(|a, b| a.0.cmp(b.0));
        for (name, tag) in entries {
            self.out.push(tag.type_id());
            self.string(name)?;
            self.payload(tag)?;
        }
        self.out.push(0);
        Ok(())
    }

    fn len(&mut self, len: usize) -> Result<(), NbtError> {
        let len = i32::try_from(len).map_err(|_| NbtError::NegativeLength(i32::MAX))?;
        self.out.extend_from_slice(&len.to_be_bytes());
        Ok(())
    }

    fn payload(&mut self, tag: &Tag) -> Result<(), NbtError> {
        match tag {
            Tag::Byte(v) => self.out.push(*v as u8),
            Tag::Short(v) => self.out.extend_from_slice(&v.to_be_bytes()),
            Tag::Int(v) => self.out.extend_from_slice(&v.to_be_bytes()),
            Tag::Long(v) => self.out.extend_from_slice(&v.to_be_bytes()),
            Tag::Float(v) => self.out.extend_from_slice(&v.to_bits().to_be_bytes()),
            Tag::Double(v) => self.out.extend_from_slice(&v.to_bits().to_be_bytes()),
            Tag::ByteArray(v) => {
                self.len(v.len())?;
                self.out.extend_from_slice(v);
            }
            Tag::String(v) => self.string(v)?,
            Tag::List(items) => {
                // As the game writes it: an empty list has element type End; a list of mixed tags
                // is written as compounds, with every element that is not a plain compound
                // wrapped as `{"": tag}` (a compound shaped like a wrapper is wrapped too).
                let first = items.first().map_or(0, Tag::type_id);
                let element = if items.iter().all(|item| item.type_id() == first) {
                    first
                } else {
                    10
                };
                self.out.push(element);
                self.len(items.len())?;
                for item in items {
                    match item {
                        Tag::Compound(c) if !is_wrapper(c) => self.compound(c)?,
                        other if element == 10 => {
                            let mut wrapper = Compound::new();
                            wrapper.insert(String::new(), other.clone());
                            self.compound(&wrapper)?;
                        }
                        other => self.payload(other)?,
                    }
                }
            }
            Tag::Compound(v) => self.compound(v)?,
            Tag::IntArray(v) => {
                self.len(v.len())?;
                for x in v {
                    self.out.extend_from_slice(&x.to_be_bytes());
                }
            }
            Tag::LongArray(v) => {
                self.len(v.len())?;
                for x in v {
                    self.out.extend_from_slice(&x.to_be_bytes());
                }
            }
        }
        Ok(())
    }
}

/// A compound that only carries one element of a mixed list (`{"": tag}`).
fn is_wrapper(c: &Compound) -> bool {
    c.len() == 1 && c.contains_key("")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mixed_lists_are_wrapped_like_the_game_does() {
        let mut styled = Compound::new();
        styled.insert("text".into(), Tag::String("Steve".into()));
        let mut lone = Compound::new();
        lone.insert(String::new(), Tag::Int(7));
        let list = Tag::List(vec![
            Tag::Compound(styled),
            Tag::String("red".into()),
            Tag::Int(3),
            Tag::Compound(lone),
        ]);
        let mut out = Vec::new();
        write_network(&mut out, &list).unwrap();
        // List of compounds: element type 10 right after the list tag id.
        assert_eq!(&out[..2], &[9, 10]);
        let (back, used) = read_network(&out).unwrap();
        assert_eq!(used, out.len());
        assert_eq!(back, Some(list));
    }

    fn sample() -> Compound {
        let mut inner = Compound::new();
        inner.insert("Name".into(), Tag::String("minecraft:stone".into()));
        let mut root = Compound::new();
        root.insert("byte".into(), Tag::Byte(-3));
        root.insert("short".into(), Tag::Short(-30_000));
        root.insert("int".into(), Tag::Int(123_456_789));
        root.insert("long".into(), Tag::Long(-9_000_000_000));
        root.insert("float".into(), Tag::Float(1.5));
        root.insert("double".into(), Tag::Double(-2.25));
        root.insert("bytes".into(), Tag::ByteArray(vec![0, 127, 255]));
        root.insert("text".into(), Tag::String("Новый мир \u{0} 😀".into()));
        root.insert("list".into(), Tag::List(vec![Tag::Int(1), Tag::Int(2)]));
        root.insert("empty".into(), Tag::List(vec![]));
        root.insert("compound".into(), Tag::Compound(inner));
        root.insert("ints".into(), Tag::IntArray(vec![1, -1]));
        root.insert("longs".into(), Tag::LongArray(vec![i64::MIN, i64::MAX]));
        root
    }

    #[test]
    fn compounds_are_written_in_name_order() {
        let root = sample();
        let mut entries: Vec<(String, Tag)> = root.clone().into_iter().collect();
        entries.reverse();
        let copy: Compound = entries.into_iter().collect();
        assert_eq!(to_bytes("", &root).unwrap(), to_bytes("", &copy).unwrap());
        let mut out = Vec::new();
        let pair = Compound::from([
            ("b".to_owned(), Tag::Byte(1)),
            ("a".to_owned(), Tag::Byte(2)),
        ]);
        write_network(&mut out, &Tag::Compound(pair)).unwrap();
        assert_eq!(out, [10, 1, 0, 1, b'a', 2, 1, 0, 1, b'b', 1, 0]);
    }

    #[test]
    fn round_trips_every_tag_type() {
        let root = sample();
        let bytes = to_bytes("Data", &root).unwrap();
        assert_eq!(from_bytes(&bytes), Ok(("Data".to_owned(), root)));
    }

    #[test]
    fn writes_nul_and_astral_characters_as_modified_utf8() {
        let mut out = Vec::new();
        write_network(&mut out, &Tag::String("\u{0}😀".into())).unwrap();
        // NUL as C0 80, the emoji as a surrogate pair of two 3-byte sequences.
        assert_eq!(
            out,
            [8, 0, 8, 0xC0, 0x80, 0xED, 0xA0, 0xBD, 0xED, 0xB8, 0x80]
        );
        assert_eq!(decode_modified_utf8(&out[3..]).unwrap(), "\u{0}😀");
        // A raw NUL byte is read as NUL too, as `readUTF` does.
        assert_eq!(decode_modified_utf8(&[b'a', 0]).unwrap(), "a\u{0}");
    }

    #[test]
    fn malformed_modified_utf8_is_refused() {
        // Standard UTF-8 for 😀 (four bytes) is not modified UTF-8.
        assert_eq!(
            decode_modified_utf8("😀".as_bytes()),
            Err(NbtError::BadString)
        );
        // A continuation byte cannot start a character; a sequence cannot stop short.
        assert_eq!(decode_modified_utf8(&[0x80]), Err(NbtError::BadString));
        assert_eq!(
            decode_modified_utf8(&[0xE0, 0x80]),
            Err(NbtError::BadString)
        );
        // An unpaired surrogate (Java keeps it) becomes U+FFFD.
        assert_eq!(
            decode_modified_utf8(&[b'x', 0xED, 0xA0, 0xBD]).unwrap(),
            "x\u{FFFD}"
        );
    }

    #[test]
    fn strings_too_long_for_modified_utf8() {
        let long = "é".repeat(40_000); // 80 000 bytes encoded
        let mut root = Compound::new();
        root.insert("text".into(), Tag::String(long.clone()));
        // Files get an empty string, as the game's file writer falls back to one.
        let bytes = to_bytes("", &root).unwrap();
        let (_, back) = from_bytes(&bytes).unwrap();
        assert_eq!(back["text"], Tag::String(String::new()));
        // Packets fail.
        let mut out = Vec::new();
        assert_eq!(
            write_network(&mut out, &Tag::String(long)),
            Err(NbtError::StringTooLong(80_000))
        );
    }

    #[test]
    fn the_budget_is_charged_like_the_game_sizes_tags() {
        // {"a": 7}: compound 48, key 28 + 2, int 12, new entry 36.
        let mut out = Vec::new();
        let one = Compound::from([("a".to_owned(), Tag::Int(7))]);
        write_network(&mut out, &Tag::Compound(one)).unwrap();
        assert!(read_network_with_quota(&out, 126).is_ok());
        assert_eq!(
            read_network_with_quota(&out, 125),
            Err(NbtError::OverQuota(125))
        );
        // A list of two shorts: 36 + 4 per slot + 10 per short.
        let mut out = Vec::new();
        write_network(&mut out, &Tag::List(vec![Tag::Short(1), Tag::Short(2)])).unwrap();
        assert!(read_network_with_quota(&out, 64).is_ok());
        assert!(read_network_with_quota(&out, 63).is_err());
        // Strings: 36 + 2 per UTF-16 unit (the emoji is two).
        let mut out = Vec::new();
        write_network(&mut out, &Tag::String("a😀".into())).unwrap();
        assert!(read_network_with_quota(&out, 42).is_ok());
        assert!(read_network_with_quota(&out, 41).is_err());
        // A byte array over the packet budget.
        let mut out = Vec::new();
        write_network(&mut out, &Tag::ByteArray(vec![0; 2 * 1024 * 1024])).unwrap();
        assert_eq!(
            read_network_with_quota(&out, NETWORK_QUOTA),
            Err(NbtError::OverQuota(NETWORK_QUOTA))
        );
        assert!(read_network(&out).is_ok());
    }

    #[test]
    fn a_list_needs_an_element_type() {
        // List of type End with one element.
        let bytes = [9, 0, 0, 0, 0, 1, 0];
        assert_eq!(read_network(&bytes), Err(NbtError::UntypedList));
        // An empty one is fine.
        assert_eq!(
            read_network(&[9, 0, 0, 0, 0, 0]),
            Ok((Some(Tag::List(Vec::new())), 6))
        );
        // Negative counts are refused.
        assert_eq!(
            read_network(&[9, 1, 0xFF, 0xFF, 0xFF, 0xFF]),
            Err(NbtError::NegativeLength(-1))
        );
    }

    #[test]
    fn nesting_stops_at_512_open_tags() {
        // Unoptimised test builds need more than the default test thread stack for 512 levels.
        std::thread::Builder::new()
            .stack_size(64 << 20)
            .spawn(nesting_limits)
            .unwrap()
            .join()
            .unwrap();
    }

    fn nesting_limits() {
        // The root compound plus 511 nested ones: 512 open at the deepest point.
        let nested = |levels: usize| {
            let mut bytes = vec![10, 0, 0];
            for _ in 1..levels {
                bytes.extend_from_slice(&[10, 0, 1, b'a']);
            }
            bytes.extend(std::iter::repeat_n(0, levels));
            bytes
        };
        assert!(from_bytes(&nested(MAX_DEPTH)).is_ok());
        assert_eq!(from_bytes(&nested(MAX_DEPTH + 1)), Err(NbtError::TooDeep));
        // Lists count as levels too.
        let mut list = Tag::Int(1);
        for _ in 0..MAX_DEPTH {
            list = Tag::List(vec![list]);
        }
        let mut out = Vec::new();
        write_network(&mut out, &list).unwrap();
        assert!(read_network(&out).is_ok());
        let mut out = Vec::new();
        write_network(&mut out, &Tag::List(vec![list])).unwrap();
        assert_eq!(read_network(&out), Err(NbtError::TooDeep));
    }

    #[test]
    fn decodes_a_hand_built_document() {
        // TAG_Compound "hello world" { TAG_String "name": "Bananrama" } as in the public format example.
        let mut bytes = vec![10, 0, 11];
        bytes.extend_from_slice(b"hello world");
        bytes.extend_from_slice(&[8, 0, 4]);
        bytes.extend_from_slice(b"name");
        bytes.extend_from_slice(&[0, 9]);
        bytes.extend_from_slice(b"Bananrama");
        bytes.push(0);
        let (name, root) = from_bytes(&bytes).unwrap();
        assert_eq!(name, "hello world");
        assert_eq!(root["name"].as_str(), Some("Bananrama"));
    }

    #[test]
    fn truncated_data_is_an_error() {
        let bytes = to_bytes("", &sample()).unwrap();
        for cut in [1, 3, bytes.len() / 2, bytes.len() - 1] {
            assert!(from_bytes(&bytes[..cut]).is_err(), "cut at {cut}");
        }
    }

    #[test]
    fn huge_lengths_do_not_allocate() {
        // A long array claiming 2^31-1 elements with nothing behind it.
        let mut bytes = vec![10, 0, 0, 12, 0, 1, b'x'];
        bytes.extend_from_slice(&i32::MAX.to_be_bytes());
        assert_eq!(from_bytes(&bytes), Err(NbtError::Eof));
    }

    #[test]
    fn deep_nesting_is_refused() {
        let mut bytes = vec![10, 0, 0];
        for _ in 0..(MAX_DEPTH + 2) {
            bytes.extend_from_slice(&[10, 0, 1, b'a']);
        }
        assert_eq!(from_bytes(&bytes), Err(NbtError::TooDeep));
    }

    #[test]
    fn network_form_has_no_root_name() {
        let mut out = Vec::new();
        write_network(&mut out, &Tag::String("hi".into())).unwrap();
        assert_eq!(out, [8, 0, 2, b'h', b'i']);

        let mut compound = Compound::new();
        compound.insert("a".into(), Tag::Byte(1));
        let mut out = Vec::new();
        write_network(&mut out, &Tag::Compound(compound.clone())).unwrap();
        assert_eq!(out, [10, 1, 0, 1, b'a', 1, 0]);

        out.push(0xEE); // the next field of the packet
        assert_eq!(
            read_network(&out),
            Ok((Some(Tag::Compound(compound)), out.len() - 1))
        );
        assert_eq!(read_network(&[0]), Ok((None, 1)));
        assert_eq!(read_network(&[10, 1, 0]), Err(NbtError::Eof));
    }

    #[test]
    fn root_must_be_a_compound() {
        assert_eq!(
            from_bytes(&[8, 0, 0, 0, 0]),
            Err(NbtError::RootNotCompound(8))
        );
    }
}
