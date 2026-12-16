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

/// A text component: `Styled::new("Home").color("gold").bold().run("/home")`. It becomes a
/// [`Text`] with `into()`.
#[derive(Debug, Clone)]
pub struct Styled {
    /// The fields of the component, without the braces.
    fields: String,
    parts: Vec<Styled>,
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
        Self {
            fields: format!("\"text\":{}", quoted(text)),
            parts: Vec::new(),
        }
    }

    /// A line of a language file (`assets/<mod id>/lang/<language>.json`), with what its `%s`
    /// stand for.
    pub fn translated(key: &str, with: &[&str]) -> Self {
        let with: Vec<String> = with.iter().map(|w| quoted(w)).collect();
        Self {
            fields: format!(
                "\"translate\":{},\"with\":[{}]",
                quoted(key),
                with.join(",")
            ),
            parts: Vec::new(),
        }
    }

    /// Like [`Styled::translated`] with texts of any kind for the `%s` (API 0.4.174).
    pub fn translated_with(key: &str, with: &[Styled]) -> Self {
        let with: Vec<String> = with.iter().map(Styled::json).collect();
        let key = quoted(key);
        Self {
            fields: format!("\"translate\":{key},\"with\":[{}]", with.join(",")),
            parts: Vec::new(),
        }
    }

    /// The head of a player by its UUID, as high as the letters around it (API 0.4.174).
    pub fn head(uuid: &str) -> Self {
        let digits: String = uuid.chars().filter(|c| *c != '-').collect();
        let id = u128::from_str_radix(&digits, 16).unwrap_or(0);
        let [a, b, c, d] = [96, 64, 32, 0].map(|shift| (id >> shift) as i32);
        Self {
            fields: format!("\"object\":\"player\",\"player\":{{\"id\":[{a},{b},{c},{d}]}}"),
            parts: Vec::new(),
        }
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

    /// What follows; it takes the style of this text where it has none of its own.
    pub fn then(mut self, text: Styled) -> Self {
        self.parts.push(text);
        self
    }

    /// The component as JSON.
    pub fn json(&self) -> String {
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
