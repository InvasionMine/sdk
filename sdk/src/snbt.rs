//! NBT as text, as the API has it everywhere (API 0.4.162): the components of a stack, the data of a
//! block and of a machine an older version of the mod saved. The engine writes the keys in order,
//! numbers with their types and nothing in between, so equal data are equal text.
//!
//! This reads only as deep as somebody asks and leaves the rest as it lies there: what a mod does not
//! know goes back the way it came.
//!
//! ```
//! use tachyon_sdk::snbt::{Compound, quote};
//!
//! let mut own = Compound::read(r#"{count:3,name:"stone"}"#).unwrap();
//! assert_eq!(own.number("count"), Some(3));
//! own.set("name", quote("oak log"));
//! assert_eq!(own.to_string(), r#"{count:3,name:"oak log"}"#);
//! ```

use std::borrow::Cow;
use std::fmt::{self, Write as _};

/// A compound: its keys in order, with the text of their values.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Compound<'a>(Vec<(Cow<'a, str>, Cow<'a, str>)>);

impl<'a> Compound<'a> {
    /// Reads `{…}`, or nothing, which is an empty one. `None` for another text.
    pub fn read(text: &'a str) -> Option<Self> {
        let mut reader = Reader { text, at: 0 };
        let mut entries = Vec::new();
        if text.is_empty() {
            return Some(Self(entries));
        }
        reader.expect(b'{')?;
        if reader.takes(b'}') {
            return Some(Self(entries));
        }
        loop {
            let key = reader.key()?;
            reader.expect(b':')?;
            entries.push((key, Cow::Borrowed(reader.value()?)));
            if !reader.takes(b',') {
                break;
            }
        }
        reader.expect(b'}')?;
        Some(Self(entries))
    }

    /// The text of the value under a key.
    pub fn get(&self, key: &str) -> Option<&str> {
        let mut entries = self.0.iter();
        entries.find(|(k, _)| k == key).map(|(_, value)| &**value)
    }

    /// The keys with the texts of their values.
    pub fn entries(&self) -> impl Iterator<Item = (&str, &str)> {
        self.0.iter().map(|(key, value)| (&**key, &**value))
    }

    /// The texts of all values, by their keys.
    pub fn values(&self) -> impl Iterator<Item = &str> {
        self.0.iter().map(|(_, value)| &**value)
    }

    /// The number under a key.
    pub fn number(&self, key: &str) -> Option<i64> {
        number(self.get(key)?)
    }

    /// The string under a key.
    pub fn string(&self, key: &str) -> Option<Cow<'_, str>> {
        string(self.get(key)?)
    }

    /// Puts the text of a value under a key, in place of the one there.
    pub fn set(&mut self, key: &'a str, value: impl Into<Cow<'a, str>>) {
        let place = self.0.iter().position(|(k, _)| **k >= *key);
        let place = place.unwrap_or(self.0.len());
        match self.0.get_mut(place) {
            Some((k, old)) if k == key => *old = value.into(),
            _ => self.0.insert(place, (key.into(), value.into())),
        }
    }

    pub fn remove(&mut self, key: &str) {
        self.0.retain(|(k, _)| k != key);
    }

    /// Sets a key, or takes it away.
    pub fn put(&mut self, key: &'a str, value: Option<String>) {
        match value {
            Some(value) => self.set(key, value),
            None => self.remove(key),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// The text as the `components` of a stack: nothing when there are none.
    pub fn components(&self) -> String {
        match self.is_empty() {
            true => String::new(),
            false => self.to_string(),
        }
    }
}

impl fmt::Display for Compound<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_char('{')?;
        for (i, (key, value)) in self.0.iter().enumerate() {
            if i > 0 {
                f.write_char(',')?;
            }
            match is_plain(key) {
                true => f.write_str(key)?,
                false => f.write_str(&quote(key))?,
            }
            f.write_char(':')?;
            f.write_str(value)?;
        }
        f.write_char('}')
    }
}

/// The texts of what is in a list. Nothing for another text, an array of numbers too.
pub fn list(text: &str) -> Vec<&str> {
    let mut reader = Reader { text, at: 0 };
    let mut all = Vec::new();
    if !reader.takes(b'[') || reader.takes(b']') {
        return all;
    }
    while let Some(value) = reader.value() {
        all.push(value);
        if !reader.takes(b',') {
            break;
        }
    }
    let arrays = ["B;", "I;", "L;"];
    let is_array = all
        .first()
        .is_some_and(|v| arrays.iter().any(|a| v.starts_with(a)));
    match is_array {
        true => Vec::new(),
        false => all,
    }
}

/// The texts of the numbers in an array of them, `[I;1,2]`.
fn array<'a>(text: &'a str, kind: &str) -> Option<impl Iterator<Item = &'a str>> {
    let inner = text.strip_prefix('[')?.strip_suffix(']')?;
    let inner = inner.trim_start().strip_prefix(kind)?.trim();
    let numbers = inner.split(',').map(str::trim);
    Some(numbers.filter(move |_| !inner.is_empty()))
}

/// The numbers of an array of them, `[I;1,2]`.
pub fn ints(text: &str) -> Option<Vec<i32>> {
    array(text, "I;")?.map(|n| n.parse().ok()).collect()
}

/// The text of such an array.
pub fn write_ints(all: impl IntoIterator<Item = i32>) -> String {
    let all: Vec<String> = all.into_iter().map(|n| n.to_string()).collect();
    format!("[I;{}]", all.join(","))
}

/// The bytes of an array of them, `[B;1b,-2b]`, as a machine has its `Data` in a save.
pub fn bytes(text: &str) -> Option<Vec<u8>> {
    let numbers = array(text, "B;")?.map(number);
    let numbers = numbers.map(|n| Some(i8::try_from(n?).ok()?.cast_unsigned()));
    numbers.collect()
}

/// The text of such an array.
pub fn write_bytes(all: &[u8]) -> String {
    let all: Vec<String> = all.iter().map(|n| format!("{}b", *n as i8)).collect();
    format!("[B;{}]", all.join(","))
}

/// A whole number, of whatever type.
pub fn number(text: &str) -> Option<i64> {
    let end = text.trim_end_matches(['b', 'B', 's', 'S', 'l', 'L']);
    end.parse().ok()
}

/// A string without its quotes.
pub fn string(text: &str) -> Option<Cow<'_, str>> {
    let quote = text.chars().next().filter(|c| matches!(c, '"' | '\''))?;
    let inner = text[1..].strip_suffix(quote)?;
    if !inner.contains('\\') {
        return Some(Cow::Borrowed(inner));
    }
    let mut out = String::with_capacity(inner.len());
    let mut signs = inner.chars();
    while let Some(sign) = signs.next() {
        if sign != '\\' {
            out.push(sign);
            continue;
        }
        let code = |signs: &mut std::str::Chars<'_>, digits: usize| {
            let hex: String = signs.by_ref().take(digits).collect();
            u32::from_str_radix(&hex, 16).ok().and_then(char::from_u32)
        };
        out.push(match signs.next()? {
            'n' => '\n',
            't' => '\t',
            'r' => '\r',
            'b' => '\u{8}',
            'f' => '\u{c}',
            's' => ' ',
            'x' => code(&mut signs, 2)?,
            'u' => code(&mut signs, 4)?,
            'U' => code(&mut signs, 8)?,
            other => other,
        });
    }
    Some(Cow::Owned(out))
}

/// A string with quotes, as the engine writes it: with `"` unless the first quote in it is one.
pub fn quote(text: &str) -> String {
    let quote = match text.chars().find(|c| matches!(c, '"' | '\'')) {
        Some('"') => '\'',
        _ => '"',
    };
    let mut out = String::with_capacity(text.len() + 2);
    out.push(quote);
    for sign in text.chars() {
        match sign {
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            '\r' => out.push_str("\\r"),
            '\u{8}' => out.push_str("\\b"),
            '\u{c}' => out.push_str("\\f"),
            sign if sign == quote => {
                out.push('\\');
                out.push(sign);
            }
            sign if (sign as u32) < 0x20 => {
                let _ = write!(out, "\\x{:02x}", sign as u32);
            }
            sign => out.push(sign),
        }
    }
    out.push(quote);
    out
}

/// Whether a key goes without quotes.
fn is_plain(key: &str) -> bool {
    let mut signs = key.chars();
    let starts = |c: char| c.is_ascii_alphabetic() || matches!(c, '.' | '_');
    let goes_on = |c: char| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '+' | '-');
    signs.next().is_some_and(starts)
        && signs.all(goes_on)
        && !key.eq_ignore_ascii_case("true")
        && !key.eq_ignore_ascii_case("false")
}

struct Reader<'a> {
    text: &'a str,
    at: usize,
}

impl<'a> Reader<'a> {
    /// The next sign that is no space.
    fn next(&mut self) -> Option<u8> {
        let bytes = self.text.as_bytes();
        while bytes.get(self.at).is_some_and(u8::is_ascii_whitespace) {
            self.at += 1;
        }
        bytes.get(self.at).copied()
    }

    fn takes(&mut self, sign: u8) -> bool {
        let is = self.next() == Some(sign);
        self.at += usize::from(is);
        is
    }

    fn expect(&mut self, sign: u8) -> Option<()> {
        self.takes(sign).then_some(())
    }

    /// Goes past a string that begins here.
    fn skip_string(&mut self, quote: u8) -> Option<()> {
        let bytes = self.text.as_bytes();
        self.at += 1;
        loop {
            match *bytes.get(self.at)? {
                b'\\' => self.at += 2,
                sign => {
                    self.at += 1;
                    if sign == quote {
                        return Some(());
                    }
                }
            }
        }
    }

    fn key(&mut self) -> Option<Cow<'a, str>> {
        let first = self.next()?;
        let start = self.at;
        if matches!(first, b'"' | b'\'') {
            self.skip_string(first)?;
            return string(&self.text[start..self.at]);
        }
        let end = self.text[start..].find(':')?;
        self.at += end;
        Some(Cow::Borrowed(self.text[start..self.at].trim_end()))
    }

    /// The text of the value that begins here.
    fn value(&mut self) -> Option<&'a str> {
        self.next()?;
        let bytes = self.text.as_bytes();
        let start = self.at;
        let mut depth = 0u32;
        while let Some(sign) = bytes.get(self.at).copied() {
            match sign {
                b'"' | b'\'' => {
                    self.skip_string(sign)?;
                    continue;
                }
                b'{' | b'[' => depth += 1,
                b'}' | b']' | b',' if depth == 0 => break,
                b'}' | b']' => depth -= 1,
                _ => {}
            }
            self.at += 1;
        }
        let text = self.text[start..self.at].trim_end();
        (depth == 0 && !text.is_empty()).then_some(text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CELL: &str = r#"{"minecraft:custom_data":{"ae2:cell":[{amount:5L,item:{components:{"minecraft:custom_name":"a, \"b\"}"},count:1,id:"minecraft:stone"}}],x:[I;1,2]},"minecraft:damage":3}"#;

    #[test]
    fn a_compound_comes_back_as_it_was() {
        let cell = Compound::read(CELL).unwrap();
        assert_eq!(cell.to_string(), CELL);
        assert_eq!(cell.number("minecraft:damage"), Some(3));
        let data = Compound::read(cell.get("minecraft:custom_data").unwrap()).unwrap();
        let entries = list(data.get("ae2:cell").unwrap());
        assert_eq!(entries.len(), 1);
        let entry = Compound::read(entries[0]).unwrap();
        assert_eq!(entry.number("amount"), Some(5));
        let item = Compound::read(entry.get("item").unwrap()).unwrap();
        assert_eq!(item.string("id").as_deref(), Some("minecraft:stone"));
        let components = Compound::read(item.get("components").unwrap()).unwrap();
        let name = components.string("minecraft:custom_name");
        assert_eq!(name.as_deref(), Some("a, \"b\"}"));
        assert!(list(data.get("x").unwrap()).is_empty());
        assert!(Compound::read("").unwrap().is_empty());
        assert!(Compound::read("{}").unwrap().is_empty());
        for wrong in ["{", "{a}", "{a:1", "[1]", "{a:{b:1}", "{a:\"b}"] {
            assert_eq!(Compound::read(wrong), None, "{wrong}");
        }
        assert_eq!(list("[ 1 , {a: 2} ]"), ["1", "{a: 2}"]);
        assert!(list("[]").is_empty());
    }

    #[test]
    fn keys_stay_in_order() {
        let mut some = Compound::read(r#"{b:1,"minecraft:c":2}"#).unwrap();
        some.set("a", "0");
        some.set("z", "9".to_owned());
        some.set("b", "7");
        some.set("bb", "8");
        assert_eq!(some.to_string(), r#"{a:0,b:7,bb:8,"minecraft:c":2,z:9}"#);
        some.put("a", None);
        some.remove("z");
        some.put("true", Some("1b".into()));
        assert_eq!(some.to_string(), r#"{b:7,bb:8,"minecraft:c":2,"true":1b}"#);
        assert_eq!(Compound::default().components(), "");
    }

    #[test]
    fn strings_keep_every_sign() {
        for text in [
            "",
            "plain",
            "a\"b",
            "it's",
            "both ' and \"",
            "\\ \n\t\u{1}",
            "юникод",
        ] {
            let quoted = quote(text);
            assert_eq!(string(&quoted).as_deref(), Some(text), "{quoted}");
        }
        assert_eq!(quote("a\"b"), "'a\"b'");
        assert_eq!(quote("it's"), "\"it's\"");
        assert_eq!(string("1b"), None);
        assert_eq!(ints("[I;1,-2, 3]"), Some(vec![1, -2, 3]));
        assert_eq!((ints("[I;]"), ints("[1,2]")), (Some(Vec::new()), None));
        assert_eq!(write_ints([1, -2]), "[I;1,-2]");
        let some = [0, 127, 128, 255];
        assert_eq!(write_bytes(&some), "[B;0b,127b,-128b,-1b]");
        assert_eq!(bytes("[B;0b, 127b,-128b,-1B]").as_deref(), Some(&some[..]));
        assert_eq!((bytes("[B;]"), bytes("[B;300]")), (Some(Vec::new()), None));
        assert_eq!(write_bytes(&[]), "[B;]");
        assert_eq!(number("-12s"), Some(-12));
        assert_eq!(number("1.5d"), None);
    }
}
