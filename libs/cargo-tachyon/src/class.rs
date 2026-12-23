//! What a Java class file says about itself: its name and parents, the classes and methods it
//! mentions, and its annotations. The code of its methods is only pointed at.

use std::collections::BTreeSet;
use std::ops::Range;

/// Annotations may hold annotations; a file that nests deeper than this is broken.
const MAX_DEPTH: u32 = 16;

/// Flags of classes, methods and fields that more than one place asks for.
pub const STATIC: u16 = 0x0008;
pub const BRIDGE: u16 = 0x0040;

#[derive(Debug, Default)]
pub struct Class {
    /// Names are as in the file: `net/minecraft/world/item/Item`.
    pub name: String,
    pub parent: String,
    pub interfaces: Vec<String>,
    pub flags: u16,
    /// Every class it mentions.
    pub classes: BTreeSet<String>,
    pub annotations: Vec<Annotation>,
    pub methods: Vec<Member>,
    pub fields: Vec<Member>,
}

/// A method or a field.
#[derive(Debug)]
pub struct Member {
    pub name: String,
    /// Its type, or the types a method takes and gives: `(ILjava/lang/String;)V`.
    pub kind: String,
    pub flags: u16,
    pub annotations: Vec<Annotation>,
    /// The place of a field's fixed value among the constants.
    pub value: Option<u16>,
    /// Where a method's code lies in the file.
    pub code: Option<Range<usize>>,
}

#[derive(Debug)]
pub struct Annotation {
    /// The class of the annotation.
    pub kind: String,
    values: Vec<(String, Value)>,
}

#[derive(Debug)]
enum Value {
    Text(String),
    Class(String),
    /// A number, or the name of a value of an enum.
    Plain(String),
    List(Vec<Value>),
    Annotation(Annotation),
}

impl Annotation {
    /// The last part of its name: `Inject`.
    pub fn short(&self) -> &str {
        let kind = self.kind.rsplit(['/', '$']).next();
        kind.unwrap_or_default()
    }

    /// The texts and classes under `key`, one or a list.
    pub fn texts(&self, key: &str) -> Vec<&str> {
        let mut texts = Vec::new();
        for (name, value) in &self.values {
            if name == key {
                value.collect(&mut texts);
            }
        }
        texts
    }

    /// As it stands in a source.
    pub fn source(&self) -> String {
        let values = self.values.iter().map(|(name, value)| {
            let value = value.source();
            format!("{name} = {value}")
        });
        let values: Vec<String> = values.collect();
        match values.is_empty() {
            true => format!("@{}", self.short()),
            false => format!("@{}({})", self.short(), values.join(", ")),
        }
    }
}

impl Value {
    fn collect<'a>(&'a self, out: &mut Vec<&'a str>) {
        match self {
            Self::Text(text) | Self::Class(text) => out.push(text),
            Self::List(all) => all.iter().for_each(|value| value.collect(out)),
            Self::Plain(_) | Self::Annotation(_) => {}
        }
    }

    fn source(&self) -> String {
        match self {
            Self::Text(text) => quoted(text),
            Self::Class(name) => format!("{name}.class"),
            Self::Plain(text) => text.clone(),
            Self::List(all) => {
                let all: Vec<String> = all.iter().map(Self::source).collect();
                format!("{{{}}}", all.join(", "))
            }
            Self::Annotation(annotation) => annotation.source(),
        }
    }
}

/// A text as a source has it.
pub fn quoted(text: &str) -> String {
    format!("{text:?}")
}

#[derive(Debug)]
pub enum Constant {
    Text(String),
    Int(i32),
    Float(f32),
    Long(i64),
    Double(f64),
    /// A class, by the number of its name. So are the next two by that of their text.
    Class(u16),
    Quoted(u16),
    MethodType(u16),
    /// A field or a method: its class, its name with the type.
    Member(u16, u16),
    /// A name and a type.
    Named(u16, u16),
    /// A field or a method as a value: how it is reached (`6` a static method), and which.
    Handle(u8, u16),
    /// A value or a call that code makes at run time: who makes it, its name with the type.
    Dynamic(u16, u16),
    Other,
}

/// How code makes something at run time: the method that does, and what that is told.
#[derive(Debug)]
pub struct Maker {
    pub method: u16,
    pub arguments: Vec<u16>,
}

/// A field or a method somewhere.
#[derive(Debug, Clone, Copy)]
pub struct Place<'a> {
    pub class: &'a str,
    pub name: &'a str,
    pub kind: &'a str,
}

#[derive(Debug, Default)]
pub struct Constants {
    all: Vec<Constant>,
    pub makers: Vec<Maker>,
}

impl Constants {
    pub fn get(&self, at: u16) -> Option<&Constant> {
        self.all.get(usize::from(at))
    }

    pub fn text(&self, at: u16) -> Option<&str> {
        match self.get(at)? {
            Constant::Text(text) => Some(text),
            _ => None,
        }
    }

    pub fn class(&self, at: u16) -> Option<&str> {
        match self.get(at)? {
            Constant::Class(name) => self.text(*name),
            _ => None,
        }
    }

    /// A name and a type.
    pub fn named(&self, at: u16) -> Option<(&str, &str)> {
        match self.get(at)? {
            Constant::Named(name, kind) => Some((self.text(*name)?, self.text(*kind)?)),
            _ => None,
        }
    }

    pub fn member(&self, at: u16) -> Option<Place<'_>> {
        match self.get(at)? {
            Constant::Member(class, named) => {
                let (name, kind) = self.named(*named)?;
                let class = self.class(*class)?;
                Some(Place { class, name, kind })
            }
            Constant::Handle(_, member) => match self.get(*member)? {
                Constant::Member(..) => self.member(*member),
                _ => None,
            },
            _ => None,
        }
    }
}

/// Reads a file from front to back.
pub struct Bytes<'a>(pub &'a [u8]);

impl<'a> Bytes<'a> {
    pub fn take(&mut self, count: usize) -> Option<&'a [u8]> {
        let (taken, rest) = self.0.split_at_checked(count)?;
        self.0 = rest;
        Some(taken)
    }

    pub fn u8(&mut self) -> Option<u8> {
        self.take(1).map(|b| b[0])
    }

    pub fn u16(&mut self) -> Option<u16> {
        self.take(2).map(|b| u16::from_be_bytes([b[0], b[1]]))
    }

    pub fn i32(&mut self) -> Option<i32> {
        let bytes = self.take(4)?;
        Some(i32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
    }

    pub fn size(&mut self) -> Option<usize> {
        self.i32().map(|n| n as u32 as usize)
    }

    fn i64(&mut self) -> Option<i64> {
        let (high, low) = (self.i32()?, self.i32()?);
        Some(i64::from(high) << 32 | i64::from(low as u32))
    }
}

/// Java writes zero and the letters beyond the first 65536 in a way of its own.
fn java_text(bytes: &[u8]) -> String {
    if let Ok(text) = std::str::from_utf8(bytes) {
        return text.to_owned();
    }
    let mut units = Vec::new();
    let mut rest = bytes.iter().map(|b| u16::from(*b));
    while let Some(first) = rest.next() {
        let mut more = || rest.next().unwrap_or(0) & 0x3F;
        units.push(match first {
            0xC0..0xE0 => (first & 0x1F) << 6 | more(),
            0xE0.. => (first & 0x0F) << 12 | more() << 6 | more(),
            _ => first,
        });
    }
    String::from_utf16_lossy(&units)
}

struct Reader<'a> {
    data: Bytes<'a>,
    /// The length of the whole file.
    whole: usize,
    constants: Constants,
}

/// What the attributes of a class, a method or a field say.
#[derive(Default)]
struct Attributes {
    annotations: Vec<Annotation>,
    value: Option<u16>,
    code: Option<Range<usize>>,
}

impl Reader<'_> {
    fn text(&mut self) -> Option<String> {
        let at = self.data.u16()?;
        self.constants.text(at).map(str::to_owned)
    }

    fn read_constants(&mut self) -> Option<()> {
        let count = usize::from(self.data.u16()?);
        let all = &mut self.constants.all;
        all.push(Constant::Other);
        while all.len() < count {
            let data = &mut self.data;
            let constant = match data.u8()? {
                1 => {
                    let length = usize::from(data.u16()?);
                    Constant::Text(java_text(data.take(length)?))
                }
                3 => Constant::Int(data.i32()?),
                4 => Constant::Float(f32::from_bits(data.i32()? as u32)),
                5 => Constant::Long(data.i64()?),
                6 => Constant::Double(f64::from_bits(data.i64()? as u64)),
                7 => Constant::Class(data.u16()?),
                8 => Constant::Quoted(data.u16()?),
                9..=11 => Constant::Member(data.u16()?, data.u16()?),
                12 => Constant::Named(data.u16()?, data.u16()?),
                15 => Constant::Handle(data.u8()?, data.u16()?),
                16 => Constant::MethodType(data.u16()?),
                17 | 18 => Constant::Dynamic(data.u16()?, data.u16()?),
                19 | 20 => {
                    data.u16()?;
                    Constant::Other
                }
                _ => return None,
            };
            // Long numbers take two places.
            let wide = matches!(constant, Constant::Long(_) | Constant::Double(_));
            all.push(constant);
            if wide {
                all.push(Constant::Other);
            }
        }
        Some(())
    }

    /// The attributes that come next; those nobody asks for are passed over.
    fn attributes(&mut self) -> Option<Attributes> {
        let mut found = Attributes::default();
        for _ in 0..self.data.u16()? {
            let name = self.text()?;
            let length = self.data.size()?;
            let start = self.whole - self.data.0.len();
            let body = self.data.take(length)?;
            let after = std::mem::replace(&mut self.data, Bytes(body));
            match name.as_str() {
                "RuntimeVisibleAnnotations" | "RuntimeInvisibleAnnotations" => {
                    for _ in 0..self.data.u16()? {
                        found.annotations.push(self.annotation(0)?);
                    }
                }
                "ConstantValue" => found.value = Some(self.data.u16()?),
                "Code" => found.code = Some(start..start + length),
                "BootstrapMethods" => {
                    for _ in 0..self.data.u16()? {
                        let method = self.data.u16()?;
                        let count = self.data.u16()?;
                        let arguments = (0..count).map(|_| self.data.u16());
                        let arguments = arguments.collect::<Option<_>>()?;
                        self.constants.makers.push(Maker { method, arguments });
                    }
                }
                _ => {}
            }
            self.data = after;
        }
        Some(found)
    }

    fn annotation(&mut self, depth: u32) -> Option<Annotation> {
        let kind = class_of(&self.text()?);
        let mut values = Vec::new();
        for _ in 0..self.data.u16()? {
            let name = self.text()?;
            values.push((name, self.value(depth)?));
        }
        Some(Annotation { kind, values })
    }

    fn value(&mut self, depth: u32) -> Option<Value> {
        if depth > MAX_DEPTH {
            return None;
        }
        Some(match self.data.u8()? {
            b's' => Value::Text(self.text()?),
            b'c' => Value::Class(class_of(&self.text()?)),
            b'[' => {
                let mut all = Vec::new();
                for _ in 0..self.data.u16()? {
                    all.push(self.value(depth + 1)?);
                }
                Value::List(all)
            }
            b'@' => Value::Annotation(self.annotation(depth + 1)?),
            b'e' => {
                self.data.u16()?;
                Value::Plain(self.text()?)
            }
            kind => {
                let at = self.data.u16()?;
                Value::Plain(match self.constants.get(at)? {
                    Constant::Int(n) if kind == b'Z' => (*n != 0).to_string(),
                    Constant::Int(n) => n.to_string(),
                    Constant::Long(n) => n.to_string(),
                    Constant::Float(n) => format!("{n:?}"),
                    Constant::Double(n) => format!("{n:?}"),
                    _ => "?".to_owned(),
                })
            }
        })
    }

    fn members(&mut self) -> Option<Vec<Member>> {
        let mut members = Vec::new();
        for _ in 0..self.data.u16()? {
            let flags = self.data.u16()?;
            let (name, kind) = (self.text()?, self.text()?);
            let Attributes {
                annotations,
                value,
                code,
            } = self.attributes()?;
            members.push(Member {
                name,
                kind,
                flags,
                annotations,
                value,
                code,
            });
        }
        Some(members)
    }
}

/// `a/b/C` of the type `La/b/C;`.
fn class_of(descriptor: &str) -> String {
    let inner = descriptor.trim_start_matches('[');
    let inner = inner.strip_prefix('L').and_then(|d| d.strip_suffix(';'));
    inner.unwrap_or(descriptor).to_owned()
}

/// `None` for what is not a whole class file.
pub fn read(data: &[u8]) -> Option<Class> {
    read_whole(data).map(|(class, _)| class)
}

/// The class with the constants its code speaks of.
pub fn read_whole(data: &[u8]) -> Option<(Class, Constants)> {
    let mut reader = Reader {
        data: Bytes(data.strip_prefix(&[0xCA, 0xFE, 0xBA, 0xBE])?),
        whole: data.len(),
        constants: Constants::default(),
    };
    reader.data.i32()?;
    reader.read_constants()?;
    let flags = reader.data.u16()?;
    let (name, parent) = (reader.data.u16()?, reader.data.u16()?);
    let mut class = Class {
        name: reader.constants.class(name)?.to_owned(),
        // Only java/lang/Object and modules have none.
        parent: reader
            .constants
            .class(parent)
            .unwrap_or_default()
            .to_owned(),
        flags,
        ..Class::default()
    };
    for _ in 0..reader.data.u16()? {
        let at = reader.data.u16()?;
        let name = reader.constants.class(at)?;
        class.interfaces.push(name.to_owned());
    }
    class.fields = reader.members()?;
    class.methods = reader.members()?;
    class.annotations = reader.attributes()?.annotations;
    let constants = reader.constants;
    for constant in &constants.all {
        if let Constant::Class(at) = constant
            && let Some(name) = constants.text(*at)
        {
            class.classes.insert(class_of(name));
        }
    }
    Some((class, constants))
}

/// Writes small class files for tests.
#[cfg(test)]
pub mod testing {
    /// A class with a parent, classes it mentions, and one `@Mixin` with a method that has an
    /// `@Inject`, if `mixin` names a target and the method it changes.
    pub fn class(name: &str, parent: &str, uses: &[&str], mixin: Option<(&str, &str)>) -> Vec<u8> {
        let mut pool = Pool::default();
        let (this, parent) = (pool.class(name), pool.class(parent));
        for class in uses {
            pool.class(class);
        }
        let mut body = Vec::new();
        for value in [0x21, this, parent, 0, 0] {
            body.extend(value.to_be_bytes());
        }
        match mixin {
            None => body.extend([0, 0, 0, 0]),
            Some((target, method)) => {
                let visible = pool.text("RuntimeVisibleAnnotations");
                let hidden = pool.text("RuntimeInvisibleAnnotations");
                let inject = pool.text("Lorg/spongepowered/asm/mixin/injection/Inject;");
                let (key, method) = (pool.text("method"), pool.text(method));
                let (name, kind) = (pool.text("onTick"), pool.text("()V"));
                for value in [1, 0, name, kind, 1, visible, 0, 14] {
                    body.extend(value.to_be_bytes());
                }
                for value in [1, inject, 1, key] {
                    body.extend(u16::to_be_bytes(value));
                }
                body.extend([b'[', 0, 1, b's']);
                body.extend(method.to_be_bytes());
                let mixin = pool.text("Lorg/spongepowered/asm/mixin/Mixin;");
                let (key, target) = (pool.text("value"), pool.text(&format!("L{target};")));
                for value in [1, hidden, 0, 14, 1, mixin, 1, key] {
                    body.extend(u16::to_be_bytes(value));
                }
                body.extend([b'[', 0, 1, b'c']);
                body.extend(target.to_be_bytes());
            }
        }
        pool.file(&body)
    }

    /// A class with one static method, which has this code.
    pub fn method_class(
        mut pool: Pool,
        class: &str,
        name: &str,
        kind: &str,
        code: &[u8],
    ) -> Vec<u8> {
        let (this, parent) = (pool.class(class), pool.class("java/lang/Object"));
        let (name, kind, attribute) = (pool.text(name), pool.text(kind), pool.text("Code"));
        let mut body = Vec::new();
        for value in [0x21, this, parent, 0, 0, 1, 9, name, kind, 1, attribute] {
            body.extend(value.to_be_bytes());
        }
        body.extend((code.len() as u32 + 12).to_be_bytes());
        body.extend([0, 9, 0, 9]);
        body.extend((code.len() as u32).to_be_bytes());
        body.extend(code);
        body.extend([0; 6]);
        pool.file(&body)
    }

    #[derive(Default)]
    pub struct Pool {
        bytes: Vec<u8>,
        count: u16,
    }

    impl Pool {
        fn add(&mut self, tag: u8, bytes: &[u8]) -> u16 {
            self.bytes.push(tag);
            self.bytes.extend(bytes);
            self.count += 1;
            self.count
        }

        fn text(&mut self, text: &str) -> u16 {
            let mut bytes = (text.len() as u16).to_be_bytes().to_vec();
            bytes.extend(text.as_bytes());
            self.add(1, &bytes)
        }

        fn class(&mut self, name: &str) -> u16 {
            let name = self.text(name);
            self.add(7, &name.to_be_bytes())
        }

        pub fn int(&mut self, number: i32) -> u16 {
            self.add(3, &number.to_be_bytes())
        }

        pub fn quoted(&mut self, text: &str) -> u16 {
            let text = self.text(text);
            self.add(8, &text.to_be_bytes())
        }

        pub fn member(&mut self, class: &str, name: &str, kind: &str) -> u16 {
            let (class, name, kind) = (self.class(class), self.text(name), self.text(kind));
            let two = |a: u16, b: u16| [a.to_be_bytes(), b.to_be_bytes()].concat();
            let named = self.add(12, &two(name, kind));
            self.add(10, &two(class, named))
        }

        /// The whole file, with what comes behind the constants.
        fn file(self, body: &[u8]) -> Vec<u8> {
            let mut file = vec![0xCA, 0xFE, 0xBA, 0xBE, 0, 0, 0, 65];
            file.extend((self.count + 1).to_be_bytes());
            file.extend(self.bytes);
            file.extend(body);
            file
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mixin() -> Vec<u8> {
        let target = "net/minecraft/world/entity/player/Player";
        testing::class("a/B", "a/Base", &["c/D"], Some((target, "tick")))
    }

    #[test]
    fn reads_names_and_annotations() {
        let class = read(&mixin()).unwrap();
        assert_eq!(
            (class.name.as_str(), class.parent.as_str()),
            ("a/B", "a/Base")
        );
        assert!(class.classes.contains("c/D"));
        assert_eq!(class.annotations[0].short(), "Mixin");
        let targets = class.annotations[0].texts("value");
        assert_eq!(targets, ["net/minecraft/world/entity/player/Player"]);
        let inject = &class.methods[0].annotations[0];
        assert_eq!(
            (inject.short(), inject.texts("method")),
            ("Inject", vec!["tick"])
        );
    }

    #[test]
    fn broken_files_do_no_harm() {
        let file = mixin();
        for cut in 0..file.len() {
            assert!(read(&file[..cut]).is_none(), "cut at {cut}");
        }
        for at in 0..file.len() {
            let mut bad = file.clone();
            bad[at] ^= 0xFF;
            let _ = read(&bad);
        }
    }
}
