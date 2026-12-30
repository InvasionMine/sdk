//! Text for players without writing JSON by hand.

use std::fmt::Write;

use crate::api::types::Text;

impl From<&str> for Text {
    fn from(text: &str) -> Self {
        Self::Plain(text.to_owned())
    }
}

impl From<String> for Text {
    fn from(text: String) -> Self {
        Self::Plain(text)
    }
}

impl From<Styled> for Text {
    fn from(text: Styled) -> Self {
        Self::Formatted(text.json())
    }
}

/// A text the game made (`items::display_name_of`), to go into another or to be followed by one:
/// `Styled::from(name).then(Styled::new(" costs 5"))`.
impl From<Text> for Styled {
    fn from(text: Text) -> Self {
        match text {
            Text::Plain(text) => Self::new(&text),
            // Inside an empty text, whose style and parts do not get in its way.
            Text::Formatted(made) => Self::new("").then(Self {
                fields: String::new(),
                parts: Vec::new(),
                made: Some(made),
            }),
        }
    }
}

/// A text component: `Styled::new("Home").color("gold").bold().run("/home")`. It becomes a
/// [`Text`] with `into()`.
#[derive(Debug, Clone)]
pub struct Styled {
    /// The fields of the component, without the braces.
    fields: String,
    parts: Vec<Styled>,
    /// A whole component somebody else wrote, in place of the others.
    made: Option<String>,
}

fn quoted(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            c if c < ' ' => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

impl Styled {
    pub fn new(text: &str) -> Self {
        Self::of(format!("\"text\":{}", quoted(text)))
    }

    fn of(fields: String) -> Self {
        Self {
            fields,
            parts: Vec::new(),
            made: None,
        }
    }

    /// A line of a language file (`assets/<mod id>/lang/<language>.json`), with what its `%s`
    /// stand for.
    pub fn translated(key: &str, with: &[&str]) -> Self {
        let with: Vec<String> = with.iter().map(|w| quoted(w)).collect();
        let key = quoted(key);
        Self::of(format!("\"translate\":{key},\"with\":[{}]", with.join(",")))
    }

    /// Like [`Styled::translated`] with texts of any kind for the `%s` (API 0.4.174).
    pub fn translated_with(key: &str, with: &[Styled]) -> Self {
        let with: Vec<String> = with.iter().map(Styled::json).collect();
        let key = quoted(key);
        Self::of(format!("\"translate\":{key},\"with\":[{}]", with.join(",")))
    }

    /// The key a binding is on now, by the name of the binding: `key.jump` of the game, or
    /// `key.mod.<mod id>.<id>` of a mod (API 0.4.269). Each client writes its own.
    pub fn keybind(name: &str) -> Self {
        Self::of(format!("\"keybind\":{}", quoted(name)))
    }

    /// The head of a player by its UUID, as high as the letters around it (API 0.4.174).
    pub fn head(uuid: &str) -> Self {
        let digits: String = uuid.chars().filter(|c| *c != '-').collect();
        let id = u128::from_str_radix(&digits, 16).unwrap_or(0);
        let [a, b, c, d] = [96, 64, 32, 0].map(|shift| (id >> shift) as i32);
        Self::of(format!(
            "\"object\":\"player\",\"player\":{{\"id\":[{a},{b},{c},{d}]}}"
        ))
    }

    fn field(mut self, name: &str, value: &str) -> Self {
        let _ = write!(self.fields, ",\"{name}\":{value}");
        self
    }

    /// A color of the game (`gold`) or `#rrggbb`.
    pub fn color(self, color: &str) -> Self {
        self.field("color", &quoted(color))
    }

    pub fn bold(self) -> Self {
        self.field("bold", "true")
    }

    pub fn italic(self) -> Self {
        self.field("italic", "true")
    }

    pub fn underlined(self) -> Self {
        self.field("underlined", "true")
    }

    /// Shown while the mouse is over the text.
    pub fn hover(self, text: Styled) -> Self {
        let value = format!("{{\"action\":\"show_text\",\"value\":{}}}", text.json());
        self.field("hover_event", &value)
    }

    /// A click runs the command as the player.
    pub fn run(self, command: &str) -> Self {
        let value = format!(
            "{{\"action\":\"run_command\",\"command\":{}}}",
            quoted(command)
        );
        self.field("click_event", &value)
    }

    /// A click puts the text into the player's chat line.
    pub fn suggest(self, text: &str) -> Self {
        let value = format!(
            "{{\"action\":\"suggest_command\",\"command\":{}}}",
            quoted(text)
        );
        self.field("click_event", &value)
    }

    /// A click puts the text into the clipboard of the player (API 0.4.230).
    pub fn copy(self, text: &str) -> Self {
        let value = format!(
            "{{\"action\":\"copy_to_clipboard\",\"value\":{}}}",
            quoted(text)
        );
        self.field("click_event", &value)
    }

    /// A click with Shift puts the text into what the player types (API 0.4.230).
    pub fn insertion(self, text: &str) -> Self {
        self.field("insertion", &quoted(text))
    }

    /// What follows; it takes the style of this text where it has none of its own.
    pub fn then(mut self, text: Styled) -> Self {
        self.parts.push(text);
        self
    }

    /// The component as JSON; texts the game made stand in it as the game wrote them, in SNBT.
    pub fn json(&self) -> String {
        if let Some(made) = &self.made {
            return made.clone();
        }
        let mut out = format!("{{{}", self.fields);
        if !self.parts.is_empty() {
            let parts: Vec<String> = self.parts.iter().map(Styled::json).collect();
            let _ = write!(out, ",\"extra\":[{}]", parts.join(","));
        }
        out.push('}');
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn texts_go_into_texts() {
        let head = Styled::head("00000001-0000-0002-ffff-ffff00000004");
        let text = Styled::translated_with("key.x", &[head, Styled::new("a").bold()]);
        assert_eq!(
            text.json(),
            r#"{"translate":"key.x","with":[{"object":"player","player":{"id":[1,2,-1,4]}},{"text":"a","bold":true}]}"#
        );
    }

    #[test]
    fn a_text_the_game_made_goes_in_whole() {
        let name = Text::Formatted(r#"{translate:"item.x",color:"aqua"}"#.into());
        let line = Styled::from(name).color("gray").then(Styled::new("!"));
        assert_eq!(
            line.json(),
            r#"{"text":"","color":"gray","extra":[{translate:"item.x",color:"aqua"},{"text":"!"}]}"#
        );
        let plain = Styled::from(Text::Plain("a".into()));
        assert_eq!(plain.json(), r#"{"text":"a"}"#);
    }

    #[test]
    fn styles_become_json() {
        let text = Styled::new("a \"b\"\n")
            .color("gold")
            .bold()
            .run("/home")
            .then(Styled::translated("key.x", &["1"]).hover(Styled::new("?")));
        assert_eq!(
            text.json(),
            r#"{"text":"a \"b\"\n","color":"gold","bold":true,"click_event":{"action":"run_command","command":"/home"},"extra":[{"translate":"key.x","with":["1"],"hover_event":{"action":"show_text","value":{"text":"?"}}}]}"#
        );
    }
}
