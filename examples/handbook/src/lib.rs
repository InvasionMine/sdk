//! Handbook: a book of Mantle, the format of the books of Tinkers' Construct, with pages made by
//! code (API 0.4.190).
//!
//! The book is files in `assets/handbook/book/manual/`, as a jar has them: the client reads and
//! shows it by itself, and the item `handbook:manual` opens it. The section `squares` has no file
//! (`"data": "no-load"`): its `extraData` says how far to count, and this mod fills it when the
//! book opens, as the section transformers of Tinkers' Construct fill its sections of materials
//! and tools. One page is a text of Mantle, the others lay out text and items where the mod says
//! (`tachyon:elements`).

use tachyon_sdk::Books;
use tachyon_sdk::events::{AddedPages, BookChange, BookText, MadePage, MantleBook};
use tachyon_sdk::prelude::*;

struct Handbook;

impl Mod for Handbook {
    fn start(_: Config) -> Result<Self, String> {
        Ok(Self)
    }
}

impl Books for Handbook {
    fn book_changes(&mut self, book: MantleBook) -> Vec<BookChange> {
        if book.id != "handbook:manual" {
            return Vec::new();
        }
        let russian = book.language == "ru_ru";
        let mut changes = Vec::new();
        for section in &book.sections {
            let Some(up_to) = up_to(&section.extra_data) else {
                continue;
            };
            let mut pages = vec![first_page(up_to, russian)];
            pages.extend((1..=up_to).map(|n| square_page(n, russian)));
            changes.push(BookChange::AddPages(AddedPages {
                section: section.name.clone(),
                after: None,
                pages,
            }));
        }
        let title = if russian { "Начало" } else { "Counting" };
        changes.push(BookChange::Texts(vec![BookText {
            key: "squares.first".into(),
            text: title.into(),
        }]));
        changes
    }
}

/// `{"handbook:squares": {"up_to": 5}}` in the section's `extraData`.
fn up_to(extra: &str) -> Option<u32> {
    let at = extra.find("\"handbook:squares\"")?;
    let rest = &extra[at..];
    let number = rest.split("\"up_to\"").nth(1)?;
    let digits: String = number
        .chars()
        .skip_while(|c| !c.is_ascii_digit())
        .take_while(char::is_ascii_digit)
        .collect();
    digits.parse().ok().map(|n: u32| n.min(16))
}

/// A text of Mantle that links to the pages after it.
fn first_page(up_to: u32, russian: bool) -> MadePage {
    let (title, words) = match russian {
        true => ("Квадраты", "Эти страницы сделал код мода: "),
        false => ("Squares", "The mod's code made these pages: "),
    };
    let mut text = vec![format!(r#"{{"text": "{words}"}}"#)];
    for n in 1..=up_to {
        text.push(format!(
            r#"{{"text": " {n}²", "color": "dark_blue", "action": "mantle:go-to-page-rtn squares.square{n}"}}"#
        ));
    }
    MadePage {
        name: "first".into(),
        kind: "mantle:text".into(),
        content: format!(r#"{{"title": "{title}", "text": [{}]}}"#, text.join(", ")),
    }
}

/// A page laid out by the mod: the square as a sum of odd numbers, and that many stones.
fn square_page(n: u32, russian: bool) -> MadePage {
    let square = n * n;
    let sum: Vec<String> = (0..n).map(|k| (2 * k + 1).to_string()).collect();
    let line = format!("{square} = {}", sum.join(" + "));
    let caption = match russian {
        true => format!("Столько камней в квадрате со стороной {n}."),
        false => format!("So many stones make a square of side {n}."),
    };
    let content = format!(
        r#"{{"title": "{n}²", "elements": [
            {{"type": "text", "x": 0, "y": 20, "width": 182, "height": 30,
              "text": [{{"text": "{line}", "color": "dark_green"}}]}},
            {{"type": "item", "x": 75, "y": 50, "scale": 2,
              "item": {{"item": "minecraft:cobblestone", "count": {square}}},
              "tooltip": ["{square}"]}},
            {{"type": "text", "x": 0, "y": 90, "width": 182, "height": 40,
              "text": [{{"text": "{caption}"}}]}}
        ]}}"#
    );
    MadePage {
        name: format!("square{n}"),
        kind: "tachyon:elements".into(),
        content,
    }
}

tachyon_sdk::run!(Handbook, books);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_section_says_how_far_to_count() {
        assert_eq!(up_to(r#"{"handbook:squares": {"up_to": 5}}"#), Some(5));
        assert_eq!(up_to(r#"{"other": 1}"#), None);
        assert_eq!(up_to(""), None);
    }

    #[test]
    fn pages_are_json_of_mantle() {
        let page = square_page(3, false);
        assert!(page.content.contains("9 = 1 + 3 + 5"));
        assert_eq!(page.name, "square3");
        assert!(first_page(2, true).content.contains("squares.square2"));
    }
}
