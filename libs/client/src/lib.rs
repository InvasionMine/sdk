//! Asks a Minecraft: Java Edition server for what the server list shows: its description, players, version and
//! latency. Any server that answers the server list ping of 1.7 and later will do, Tachyon's too.
//!
//! ```no_run
//! use std::time::Duration;
//!
//! let status = tachyon_client::status("localhost:25565", Duration::from_secs(5))?;
//! println!("{}: {}/{} players", status.description, status.online, status.max);
//! # Ok::<(), tachyon_client::Error>(())
//! ```
//!
//! SRV records are not looked up: name the port when the server has one of its own. The old ping of 1.6 and before
//! is not spoken. Everything a server sends is limited in size and time.

use std::fmt;
use std::io::{self, Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::time::{Duration, Instant};

use serde_json::Value;

/// The port of a server whose address names none.
pub const DEFAULT_PORT: u16 = 25565;
/// The longest packet a server may send before anyone has joined it.
const MAX_PACKET: usize = (1 << 21) - 1;
/// Texts inside each other, at most.
const MAX_DEPTH: usize = 64;

/// What a server says about itself.
#[derive(Debug, Clone, PartialEq)]
pub struct Status {
    /// The description as plain text, without colours.
    pub description: String,
    /// The name of the server's version, such as `1.21.4`. Servers may write anything here.
    pub version: String,
    /// The number of the protocol the server speaks.
    pub protocol: i64,
    pub online: i64,
    pub max: i64,
    /// Names of some of the players, if the server tells.
    pub players: Vec<String>,
    /// The icon as `data:image/png;base64,...`.
    pub favicon: Option<String>,
    /// How long an echo took. `None`: the server closed the connection instead.
    pub latency: Option<Duration>,
    /// All of the answer, for what is not above.
    pub json: Value,
}

#[derive(Debug)]
pub enum Error {
    /// The address has no host, or its port is not a number.
    Address(String),
    /// No connection, or it ended.
    Io(io::Error),
    /// The server did not answer in time.
    Timeout,
    /// The answer is not one of a Minecraft server.
    Answer(&'static str),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Address(address) => write!(f, "`{address}` is not the address of a server"),
            Self::Io(error) => write!(f, "no connection to the server: {error}"),
            Self::Timeout => f.write_str("the server did not answer in time"),
            Self::Answer(why) => write!(f, "this is not a Minecraft server: {why}"),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(error) => Some(error),
            _ => None,
        }
    }
}

impl From<io::Error> for Error {
    fn from(error: io::Error) -> Self {
        match error.kind() {
            io::ErrorKind::TimedOut | io::ErrorKind::WouldBlock => Self::Timeout,
            _ => Self::Io(error),
        }
    }
}

/// Asks the server at `address` (`host`, `host:port` or `[IPv6]:port`). `timeout` is for everything together but
/// the lookup of the name, which the system limits.
pub fn status(address: &str, timeout: Duration) -> Result<Status, Error> {
    let (host, port) = split_address(address)?;
    let until = Instant::now() + timeout;
    let mut line = Line {
        stream: connect(host, port, until)?,
        until,
    };
    // The handshake: protocol -1 asks without being a client of any version, 1 is the state of the server list.
    let mut hello = Vec::new();
    put_varint(&mut hello, -1);
    put_varint(&mut hello, host.len() as i32);
    hello.extend(host.as_bytes());
    hello.extend(port.to_be_bytes());
    put_varint(&mut hello, 1);
    line.send(0, &hello)?;
    line.send(0, &[])?;
    let body = line.receive(0)?;
    let mut rest = body.as_slice();
    let length = usize::try_from(varint(&mut rest)?).map_err(|_| Error::Answer("a bad length"))?;
    let text = rest
        .get(..length)
        .ok_or(Error::Answer("the text is cut short"))?;
    let json = serde_json::from_slice(text).map_err(|_| Error::Answer("the text is not JSON"))?;
    let mut status = read_status(json)?;
    status.latency = line.echo().ok();
    Ok(status)
}

fn split_address(address: &str) -> Result<(&str, u16), Error> {
    let bad = || Error::Address(address.to_owned());
    let (host, port) = match address.strip_prefix('[') {
        Some(rest) => {
            let (host, port) = rest.split_once(']').ok_or_else(bad)?;
            match port {
                "" => (host, None),
                port => (host, Some(port.strip_prefix(':').ok_or_else(bad)?)),
            }
        }
        // More than one colon without brackets: an IPv6 address alone.
        None if address.matches(':').count() > 1 => (address, None),
        None => match address.split_once(':') {
            Some((host, port)) => (host, Some(port)),
            None => (address, None),
        },
    };
    if host.is_empty() || host.len() > 255 {
        return Err(bad());
    }
    let port = port.map_or(Ok(DEFAULT_PORT), |p| p.parse().map_err(|_| bad()))?;
    Ok((host, port))
}

fn left(until: Instant) -> Result<Duration, Error> {
    let left = until.saturating_duration_since(Instant::now());
    if left.is_zero() {
        return Err(Error::Timeout);
    }
    Ok(left)
}

fn connect(host: &str, port: u16, until: Instant) -> Result<TcpStream, Error> {
    let mut last = Error::Address(host.to_owned());
    for address in (host, port).to_socket_addrs()? {
        match TcpStream::connect_timeout(&address, left(until)?) {
            Ok(stream) => {
                stream.set_nodelay(true)?;
                return Ok(stream);
            }
            Err(error) => last = error.into(),
        }
    }
    Err(last)
}

/// A connection that ends at a time.
struct Line {
    stream: TcpStream,
    until: Instant,
}

impl Read for Line {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        let left = left(self.until).map_err(|_| io::Error::from(io::ErrorKind::TimedOut))?;
        self.stream.set_read_timeout(Some(left))?;
        self.stream.read(buffer)
    }
}

impl Line {
    fn send(&mut self, id: i32, fields: &[u8]) -> Result<(), Error> {
        let mut body = Vec::new();
        put_varint(&mut body, id);
        body.extend(fields);
        let mut packet = Vec::new();
        put_varint(&mut packet, body.len() as i32);
        packet.extend(body);
        self.stream.set_write_timeout(Some(left(self.until)?))?;
        Ok(self.stream.write_all(&packet)?)
    }

    /// The fields of the next packet, which has to be `id`.
    fn receive(&mut self, id: i32) -> Result<Vec<u8>, Error> {
        let length = usize::try_from(varint(self)?).unwrap_or(usize::MAX);
        if length > MAX_PACKET {
            return Err(Error::Answer("the packet is too long"));
        }
        // Grows with what comes, not with what was promised.
        let mut body = Vec::new();
        self.by_ref().take(length as u64).read_to_end(&mut body)?;
        if body.len() < length {
            return Err(Error::Io(io::ErrorKind::UnexpectedEof.into()));
        }
        let mut rest = body.as_slice();
        if varint(&mut rest)? != id {
            return Err(Error::Answer("another packet than asked for"));
        }
        Ok(rest.to_vec())
    }

    fn echo(&mut self) -> Result<Duration, Error> {
        let payload = 0x7461_6368_796F_6E00_i64.to_be_bytes();
        let sent = Instant::now();
        self.send(1, &payload)?;
        match self.receive(1)? == payload {
            true => Ok(sent.elapsed()),
            false => Err(Error::Answer("another echo")),
        }
    }
}

fn put_varint(out: &mut Vec<u8>, value: i32) {
    let mut left = value as u32;
    while left >= 0x80 {
        out.push(left as u8 | 0x80);
        left >>= 7;
    }
    out.push(left as u8);
}

fn varint(from: &mut impl Read) -> Result<i32, Error> {
    let mut value = 0u32;
    for at in 0..5 {
        let mut byte = [0];
        from.read_exact(&mut byte)?;
        value |= u32::from(byte[0] & 0x7F) << (7 * at);
        if byte[0] & 0x80 == 0 {
            return Ok(value as i32);
        }
    }
    Err(Error::Answer("a number is too long"))
}

fn read_status(json: Value) -> Result<Status, Error> {
    if !json.is_object() {
        return Err(Error::Answer("the text is not an object"));
    }
    let text = |value: &Value| value.as_str().map(str::to_owned);
    let mut description = String::new();
    plain(&json["description"], 0, &mut description);
    let sample = json["players"]["sample"].as_array();
    let players = sample.into_iter().flatten();
    Ok(Status {
        description: without_codes(&description),
        version: text(&json["version"]["name"]).unwrap_or_default(),
        protocol: json["version"]["protocol"].as_i64().unwrap_or(-1),
        online: json["players"]["online"].as_i64().unwrap_or(0),
        max: json["players"]["max"].as_i64().unwrap_or(0),
        players: players.filter_map(|one| text(&one["name"])).collect(),
        favicon: text(&json["favicon"]),
        latency: None,
        json,
    })
}

/// The text of a component: a string, a list, or an object with `text` or `translate` and `extra`.
fn plain(component: &Value, depth: usize, out: &mut String) {
    if depth > MAX_DEPTH {
        return;
    }
    match component {
        Value::String(text) => out.push_str(text),
        Value::Array(all) => all.iter().for_each(|one| plain(one, depth + 1, out)),
        Value::Object(fields) => {
            // Without the game's language files a translated text is its fallback or its key.
            let mut own = ["text", "fallback", "translate"].iter();
            if let Some(text) = own.find_map(|key| fields.get(*key)?.as_str()) {
                out.push_str(text);
            }
            if let Some(extra) = fields.get("extra") {
                plain(extra, depth + 1, out);
            }
        }
        _ => {}
    }
}

/// Takes the old codes of colours out: `§` and the character after it.
fn without_codes(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        if c == '§' {
            chars.next();
        } else {
            out.push(c);
        }
    }
    out
}

/// The example of the README is compiled with the tests.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct Readme;

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::TcpListener;

    const WAIT: Duration = Duration::from_secs(10);

    /// A server that answers one client with `json`, and with an echo if `echoes`.
    fn serve(json: &'static str, echoes: bool) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap().to_string();
        std::thread::spawn(move || {
            let (stream, _) = listener.accept().unwrap();
            let until = Instant::now() + WAIT;
            let mut line = Line { stream, until };
            let hello = line.receive(0).unwrap();
            // Protocol -1, the host, the port, the state of the server list.
            assert_eq!(hello[..5], [0xFF, 0xFF, 0xFF, 0xFF, 0x0F]);
            assert_eq!(hello[5] as usize, "127.0.0.1".len());
            assert_eq!(hello.last(), Some(&1));
            assert!(line.receive(0).unwrap().is_empty());
            let mut answer = Vec::new();
            put_varint(&mut answer, json.len() as i32);
            answer.extend(json.as_bytes());
            line.send(0, &answer).unwrap();
            if echoes {
                let payload = line.receive(1).unwrap();
                line.send(1, &payload).unwrap();
            }
        });
        address
    }

    #[test]
    fn reads_the_entry_of_a_server() {
        let address = serve(
            r#"{"version":{"name":"1.21.4","protocol":769},"players":{"max":20,"online":2,
                "sample":[{"name":"ann","id":""},{"name":"bob","id":""}]},
                "description":{"text":"§aHi ","extra":["all ",{"translate":"x.y","fallback":"there"}]}}"#,
            true,
        );
        let status = status(&address, WAIT).unwrap();
        assert_eq!(status.description, "Hi all there");
        assert_eq!((status.version.as_str(), status.protocol), ("1.21.4", 769));
        assert_eq!((status.online, status.max), (2, 20));
        assert_eq!(status.players, ["ann", "bob"]);
        assert!(status.favicon.is_none() && status.latency.is_some());
    }

    #[test]
    fn a_server_without_an_echo_has_no_latency() {
        let status = status(&serve(r#"{"description":"old"}"#, false), WAIT).unwrap();
        assert_eq!((status.description.as_str(), status.latency), ("old", None));
    }

    #[test]
    fn what_is_no_server_is_told() {
        let answer = status(&serve("[]", false), WAIT);
        assert!(matches!(answer, Err(Error::Answer(_))), "{answer:?}");
        // Someone who listens and says nothing.
        let silent = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = silent.local_addr().unwrap().to_string();
        let answer = status(&address, Duration::from_millis(100));
        assert!(matches!(answer, Err(Error::Timeout)), "{answer:?}");
    }

    #[test]
    fn addresses() {
        let good = |address, host, port| assert_eq!(split_address(address).unwrap(), (host, port));
        good("example.org", "example.org", 25565);
        good("example.org:1", "example.org", 1);
        good("::1", "::1", 25565);
        good("[::1]:7", "::1", 7);
        good("[::1]", "::1", 25565);
        for bad in ["", ":1", "host:", "host:70000", "[::1", "[::1]7"] {
            assert!(split_address(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn numbers() {
        for value in [0, 1, 127, 128, 25565, i32::MAX, -1, i32::MIN] {
            let mut bytes = Vec::new();
            put_varint(&mut bytes, value);
            assert_eq!(varint(&mut bytes.as_slice()).unwrap(), value);
        }
        assert!(varint(&mut [0xFF; 6].as_slice()).is_err());
    }
}
