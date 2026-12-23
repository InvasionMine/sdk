//! What a mod's licence lets a port take. A guess from names and well-known sentences, to warn in
//! time: what counts is the licence itself and what the authors say.

/// Kinds of licences by what a port may do, from the freest to the strictest.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Licence {
    /// MIT, BSD, Apache, Unlicense, CC0, CC BY: take what you like, name the authors.
    Free(&'static str),
    /// The GPL family, MPL, CC BY-SA: what is taken keeps its licence.
    Share(&'static str),
    /// Creative Commons with NC or ND, or a licence this tool does not know.
    Limits(&'static str),
    /// All rights reserved, or nothing said, which is the same.
    Reserved(&'static str),
}

/// Words in the name of a licence. The first that fits counts, so the longer ones stand first.
const NAMES: &[(&[&str], Licence)] = &[
    (
        &["all rights reserved", "arr", "proprietary"],
        Licence::Reserved("All Rights Reserved"),
    ),
    (
        &["nc", "noncommercial", "non-commercial"],
        Licence::Limits("a non-commercial licence"),
    ),
    (
        &["nd", "noderivatives", "noderivs"],
        Licence::Limits("a no-derivatives licence"),
    ),
    (
        &["polyform", "osmium"],
        Licence::Limits("a licence of limited use"),
    ),
    (&["agpl", "affero"], Licence::Share("AGPL")),
    (
        &["lgpl", "lesser general public", "lesser public"],
        Licence::Share("LGPL"),
    ),
    (&["gpl", "gnu"], Licence::Share("GPL")),
    (&["mpl", "mozilla"], Licence::Share("MPL")),
    (&["eupl"], Licence::Share("EUPL")),
    (&["sa", "sharealike"], Licence::Share("CC BY-SA")),
    (&["mit"], Licence::Free("MIT")),
    (&["apache"], Licence::Free("Apache")),
    (&["bsd"], Licence::Free("BSD")),
    (&["isc"], Licence::Free("ISC")),
    (&["zlib"], Licence::Free("zlib")),
    (
        &["unlicense", "public domain", "wtfpl", "0bsd"],
        Licence::Free("public domain"),
    ),
    (&["cc0"], Licence::Free("CC0")),
    (&["cc by", "attribution"], Licence::Free("CC BY")),
];

const FORBIDS: Licence = Licence::Reserved("All Rights Reserved");

/// How far behind "all rights reserved" a licence may begin to be about the same thing. BSD and
/// MIT texts may have those words in the lines about their authors.
const NEAR: usize = 400;

/// Parts of the names of Creative Commons licences. They count before [`SENTENCES`], which know
/// them as CC BY.
const LIMITS: &[(&str, Licence)] = &[
    (
        "attribution-noncommercial",
        Licence::Limits("a non-commercial licence"),
    ),
    (
        "attribution-noderiv",
        Licence::Limits("a no-derivatives licence"),
    ),
    ("attribution-sharealike", Licence::Share("CC BY-SA")),
];

/// Sentences of the licences themselves, in lower case with single spaces. The one that comes
/// first in a text counts: the GPL ends with words about the LGPL, and a mod that forbids
/// everything lists the licences of its libraries below.
const SENTENCES: &[(&str, Licence)] = &[
    ("may not be altered", FORBIDS),
    ("may not be copied", FORBIDS),
    ("may not be distributed", FORBIDS),
    ("may not be redistributed", FORBIDS),
    ("express written permission", FORBIDS),
    ("gnu affero general public license", Licence::Share("AGPL")),
    ("gnu lesser general public license", Licence::Share("LGPL")),
    ("gnu general public license", Licence::Share("GPL")),
    ("mozilla public license", Licence::Share("MPL")),
    (
        "permission is hereby granted, free of charge",
        Licence::Free("MIT"),
    ),
    ("apache license", Licence::Free("Apache")),
    (
        "redistribution and use in source and binary forms",
        Licence::Free("BSD"),
    ),
    (
        "released into the public domain",
        Licence::Free("public domain"),
    ),
    ("cc0 1.0", Licence::Free("CC0")),
    ("creative commons attribution", Licence::Free("CC BY")),
];

impl Licence {
    /// Of the name in a mod's metadata.
    pub fn of_name(name: &str) -> Self {
        let lower = name.to_lowercase();
        // Whole words, so that "mit" is not found in "limited"; with digits cut off: "gplv3".
        let words: String = lower
            .chars()
            .map(|c| if c.is_alphanumeric() { c } else { ' ' })
            .collect();
        let words: Vec<&str> = words.split_whitespace().collect();
        let words = format!(" {} ", words.join(" "));
        let has = |word: &str| {
            let word = format!(" {}", word.replace('-', " "));
            let found = words.match_indices(&word);
            let mut after = found.map(|(at, all)| &words[at + all.len()..]);
            after.any(|rest| {
                let rest = rest.trim_start_matches(|c: char| c == 'v' || c.is_ascii_digit());
                rest.starts_with(' ')
            })
        };
        let known = NAMES.iter().find(|(all, _)| all.iter().any(|w| has(w)));
        match known {
            Some((_, licence)) => *licence,
            None if lower.trim().is_empty() => Self::Reserved("nothing said"),
            None => Self::Limits("a licence this tool does not know"),
        }
    }

    /// Of the text of a licence.
    pub fn of_text(text: &str) -> Self {
        let words: Vec<&str> = text.split_whitespace().collect();
        let text = words.join(" ").to_lowercase();
        let limits = LIMITS.iter().find(|(words, _)| text.contains(words));
        let known = SENTENCES
            .iter()
            .filter_map(|(words, l)| Some((text.find(words)?, *l)));
        let known = known.min_by_key(|(at, _)| *at);
        let reserved = text.find("all rights reserved");
        match (limits, known, reserved) {
            (Some((_, licence)), ..) => *licence,
            (_, Some((at, _)), Some(reserved)) if at > reserved + NEAR => FORBIDS,
            (_, Some((_, licence)), _) => licence,
            (_, None, Some(_)) => FORBIDS,
            _ => Self::Limits("a text this tool does not know"),
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Free(name) | Self::Share(name) | Self::Limits(name) | Self::Reserved(name) => {
                name
            }
        }
    }

    /// Whether files may be copied without asking.
    pub fn lets_copy(self) -> bool {
        matches!(self, Self::Free(_) | Self::Share(_))
    }
}

/// Whether a file of this name tells the licence.
pub fn is_about(path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or(path).to_lowercase();
    let starts = ["license", "licence", "copying", "unlicense"];
    let is_text = !name.ends_with(".class") && !name.ends_with(".png") && !name.ends_with(".json");
    is_text && starts.iter().any(|start| name.starts_with(start))
}

/// Whether such a file speaks of the mod `id` itself. Below `META-INF/` and under the names of
/// others are the licences of libraries.
pub fn is_of_mod(path: &str, id: &str) -> bool {
    let path = path.to_lowercase();
    let starts = ["license", "licence", "copying", "unlicense"];
    let rest = starts.iter().find_map(|start| path.strip_prefix(start));
    rest.is_some_and(|rest| {
        ["", ".txt", ".md", ".lesser"].contains(&rest)
            || (!id.is_empty() && !rest.contains('/') && rest.contains(&id.to_lowercase()))
    })
}

/// What the licences of one mod together mean for a port.
pub fn verdict(all: &[Licence]) -> String {
    let Some(strictest) = all.iter().max() else {
        return verdict(&[Licence::Reserved("nothing said")]);
    };
    let mut text = match strictest {
        Licence::Free(name) => format!(
            "{name}: code, pictures and texts may be carried over. Name the authors and keep the licence text in the port."
        ),
        Licence::Share(name) => format!(
            "{name}: what you carry over keeps this licence, and so does code that is translated from the original: the port's sources are then published under it. To stay free of it, write the code anew from what the mod does and draw your own pictures."
        ),
        Licence::Limits(name) => format!(
            "{name}: read it. Until it plainly allows what you plan, treat it as All Rights Reserved and ask the authors."
        ),
        Licence::Reserved(name) => format!(
            "{name}: without written permission of the authors take no code, pictures, texts or name. What the mod does is not protected: a mod with a name, code and pictures of its own may do the same."
        ),
    };
    if all.iter().any(|licence| licence != strictest) {
        let names: Vec<&str> = all.iter().map(|l| l.name()).collect();
        text.push_str(&format!(
            "\nThe file speaks of several licences ({}). Find out which is the mod's own and which belongs to a library or to the pictures only; the strictest one is assumed here.",
            names.join("; ")
        ));
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn knows_the_usual_names() {
        for (name, licence) in [
            ("MIT", Licence::Free("MIT")),
            ("The MIT License (MIT)", Licence::Free("MIT")),
            ("LGPL-3.0-or-later", Licence::Share("LGPL")),
            ("GNU LGPLv3", Licence::Share("LGPL")),
            ("GPLv3", Licence::Share("GPL")),
            (
                "Lesser Terms",
                Licence::Limits("a licence this tool does not know"),
            ),
            (
                "CC-BY-NC-SA-4.0",
                Licence::Limits("a non-commercial licence"),
            ),
            ("CC BY 4.0", Licence::Free("CC BY")),
            ("CC0-1.0", Licence::Free("CC0")),
            ("Apache-2.0", Licence::Free("Apache")),
            (
                "All Rights Reserved",
                Licence::Reserved("All Rights Reserved"),
            ),
            ("ARR", Licence::Reserved("All Rights Reserved")),
            ("", Licence::Reserved("nothing said")),
            (
                "Limited use",
                Licence::Limits("a licence this tool does not know"),
            ),
        ] {
            assert_eq!(Licence::of_name(name), licence, "{name}");
        }
    }

    #[test]
    fn the_strictest_counts() {
        let bsd = "Copyright X. All rights reserved.\n Redistribution and use in source\nand binary forms";
        assert_eq!(Licence::of_text(bsd), Licence::Free("BSD"));
        let gpl = "GNU GENERAL PUBLIC LICENSE Version 3 ... noncommercially ... use the GNU Lesser General Public License instead";
        assert_eq!(Licence::of_text(gpl), Licence::Share("GPL"));
        let libraries = "All Rights Reserved. This mod may not be altered without permission. It includes: Forge, GNU Lesser General Public License";
        assert_eq!(Licence::of_text(libraries), FORBIDS);
        let far = format!(
            "(c) X. All rights reserved. {} Apache License",
            "word ".repeat(100)
        );
        assert_eq!(Licence::of_text(&far), FORBIDS);
        let own = "All Rights Reserved. May not be distributed";
        let all = [Licence::Free("MIT"), Licence::of_text(own)];
        let text = verdict(&all);
        assert!(text.starts_with("All Rights Reserved") && text.contains("several licences"));
        assert!(verdict(&[]).starts_with("nothing said"));
        assert!(!all[1].lets_copy() && all[0].lets_copy());
    }

    #[test]
    fn finds_the_files() {
        assert!(is_about("META-INF/LICENSE_lamps.txt") && is_about("license"));
        assert!(!is_about("a/LicenseScreen.class") && !is_about("README.md"));
        assert!(is_of_mod("LICENSE.txt", "lamps") && is_of_mod("LICENSE_lamps", "lamps"));
        assert!(!is_of_mod("META-INF/LICENSE", "lamps") && !is_of_mod("LICENSE-lua", "lamps"));
    }
}
