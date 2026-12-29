//! Commands as a tree, and their arguments by name.

use std::ops::{Bound, RangeBounds};

use crate::api::commands::{
    ArgumentKind, ArgumentValue, CommandNode, CommandSpec, Invocation, MoreKind, MoreKindOf,
    accept_item_or_tag, accept_long, accept_number, blame, register, register_typed,
    require_permission,
};
use crate::api::types::{BlockPos, Entity, ItemStack, Player, Vec3};

/// A part of a command: a word ([`literal`]) or an argument ([`argument`]), with what can follow.
#[derive(Debug, Clone)]
pub struct Node {
    name: String,
    argument: Option<ArgumentKind>,
    /// One of the kinds of `register-typed` (API 0.4.179).
    more: Option<MoreKind>,
    /// A kind said after the command is registered (API 0.4.229).
    later: Option<LaterKind>,
    /// The permission of the mod it is behind (API 0.4.229).
    needs: Option<String>,
    runs: bool,
    permission: u8,
    suggestions: Vec<String>,
    children: Vec<Node>,
}

/// The kinds of `accept-long` and `accept-item-or-tag` (API 0.4.229) and of `accept-number` (API 0.4.258).
#[derive(Debug, Clone, Copy, PartialEq)]
enum LaterKind {
    Long {
        least: Option<i64>,
        most: Option<i64>,
    },
    Number {
        least: Option<f64>,
        most: Option<f64>,
    },
    ItemOrTag,
}

/// What is said of a node of a command once it is registered (API 0.4.229).
#[derive(Debug, Clone, PartialEq)]
enum Rule {
    Kind(LaterKind),
    Needs(String),
}

impl Rule {
    fn say(&self, path: &[String]) -> Result<(), String> {
        match self {
            Self::Kind(LaterKind::Long { least, most }) => accept_long(path, *least, *most),
            Self::Kind(LaterKind::Number { least, most }) => accept_number(path, *least, *most),
            Self::Kind(LaterKind::ItemOrTag) => accept_item_or_tag(path),
            Self::Needs(permission) => require_permission(path, permission),
        }
    }
}

/// A word of a command.
pub fn literal(word: &str) -> Node {
    Node {
        name: word.to_owned(),
        argument: None,
        more: None,
        later: None,
        needs: None,
        runs: false,
        permission: 0,
        suggestions: Vec::new(),
        children: Vec::new(),
    }
}

/// An argument; [`Invocation`] has it under this name.
pub fn argument(name: &str, kind: ArgumentKind) -> Node {
    Node {
        argument: Some(kind),
        ..literal(name)
    }
}

/// An argument that is an id or a `#tag` (`minecraft:stone`, `#minecraft:logs`); its value is a
/// text with the namespace written out (API 0.4.179).
pub fn identifier(name: &str) -> Node {
    Node {
        more: Some(MoreKind::Identifier),
        ..argument(name, ArgumentKind::Word)
    }
}

/// An argument that is any SNBT value (`{Count:3b}`, `[1,2]`, `5.0f`); its value is a text, the
/// SNBT as the game writes it (API 0.4.179).
pub fn snbt_argument(name: &str) -> Node {
    Node {
        more: Some(MoreKind::Snbt),
        ..argument(name, ArgumentKind::Word)
    }
}

/// An argument that is a whole number of 64 bits in `range` (API 0.4.229), `0..` or `..=100`, with the
/// errors of the game for others; [`Invocation::long_at`] reads it.
pub fn long_argument(name: &str, range: impl RangeBounds<i64>) -> Node {
    let least = match range.start_bound() {
        Bound::Included(least) => Some(*least),
        Bound::Excluded(below) => Some(below.saturating_add(1)),
        Bound::Unbounded => None,
    };
    let most = match range.end_bound() {
        Bound::Included(most) => Some(*most),
        Bound::Excluded(above) => Some(above.saturating_sub(1)),
        Bound::Unbounded => None,
    };
    Node {
        later: Some(LaterKind::Long { least, most }),
        ..argument(name, ArgumentKind::Word)
    }
}

/// An argument that is a number with a point in `range` (API 0.4.258), `0.0..=1.0`, with the errors of
/// the game for others; [`Invocation::number_at`] reads it. A bound left out of the range by `..`
/// is in it here: the game has no other.
pub fn number_argument(name: &str, range: impl RangeBounds<f64>) -> Node {
    let bound = |bound: Bound<&f64>| match bound {
        Bound::Included(at) | Bound::Excluded(at) => Some(*at),
        Bound::Unbounded => None,
    };
    Node {
        later: Some(LaterKind::Number {
            least: bound(range.start_bound()),
            most: bound(range.end_bound()),
        }),
        ..argument(name, ArgumentKind::Number)
    }
}

/// An argument that is an item, with components or without, or a tag of items (API 0.4.229):
/// [`Invocation::item_at`] has the item, [`Invocation::text_at`] the tag (`#minecraft:planks`).
pub fn item_or_tag(name: &str) -> Node {
    Node {
        later: Some(LaterKind::ItemOrTag),
        ..argument(name, ArgumentKind::Word)
    }
}

impl Node {
    /// The command may end here.
    pub fn runs(mut self) -> Self {
        self.runs = true;
        self
    }

    /// The permission level this part needs, 0 to 4.
    pub fn permission(mut self, level: u8) -> Self {
        self.permission = level;
        self
    }

    /// The permission of the mod this part needs (API 0.4.229), declared before the command is registered
    /// (`permissions::declare("edit", 2)`), in place of a level: who was granted it sees and uses
    /// the part whatever their level.
    pub fn needs(mut self, permission: &str) -> Self {
        self.needs = Some(permission.to_owned());
        self
    }

    /// Words to offer for an argument.
    pub fn suggest(mut self, words: &[&str]) -> Self {
        self.suggestions = words.iter().map(|&w| w.to_owned()).collect();
        self
    }

    /// Adds something that can follow.
    pub fn then(mut self, child: Node) -> Self {
        self.children.push(child);
        self
    }

    /// What is said of this node and those after it once the command is registered, each with the
    /// names that lead to it.
    fn rules(&self, above: &[String], out: &mut Vec<(Vec<String>, Rule)>) {
        let mut path = above.to_vec();
        path.push(self.name.clone());
        let kind = self.later.map(Rule::Kind);
        let needs = self.needs.clone().map(Rule::Needs);
        out.extend(
            kind.into_iter()
                .chain(needs)
                .map(|rule| (path.clone(), rule)),
        );
        for child in &self.children {
            child.rules(&path, out);
        }
    }

    fn flatten(self, parent: Option<u32>, out: &mut Vec<CommandNode>, kinds: &mut Vec<MoreKindOf>) {
        let index = out.len() as u32;
        if let Some(kind) = self.more {
            kinds.push(MoreKindOf { node: index, kind });
        }
        out.push(CommandNode {
            parent,
            name: self.name,
            argument: self.argument,
            executes: self.runs,
            permission: self.permission,
            suggestions: self.suggestions,
        });
        for child in self.children {
            child.flatten(Some(index), out, kinds);
        }
    }
}

/// A command of the mod, registered in [`Mod::start`](crate::Mod::start):
///
/// ```ignore
/// Command::new("home", "Takes you home")
///     .runs()
///     .then(argument("name", ArgumentKind::Word).runs())
///     .register()?;
/// ```
#[derive(Debug, Clone)]
pub struct Command {
    root: Node,
    description: String,
}

impl Command {
    pub fn new(name: &str, description: &str) -> Self {
        Self {
            root: literal(name),
            description: description.to_owned(),
        }
    }

    /// The command works without anything after its name.
    pub fn runs(mut self) -> Self {
        self.root = self.root.runs();
        self
    }

    /// The permission level the command needs, 0 to 4.
    pub fn permission(mut self, level: u8) -> Self {
        self.root = self.root.permission(level);
        self
    }

    /// The permission of the mod the command needs (API 0.4.229), see [`Node::needs`].
    pub fn needs(mut self, permission: &str) -> Self {
        self.root = self.root.needs(permission);
        self
    }

    /// Adds something that can follow the name.
    pub fn then(mut self, child: Node) -> Self {
        self.root = self.root.then(child);
        self
    }

    /// The command as the API takes it.
    pub fn spec(self) -> CommandSpec {
        self.typed_spec().0
    }

    /// The command and its arguments of more kinds (API 0.4.179), as `register-typed` takes them.
    pub fn typed_spec(self) -> (CommandSpec, Vec<MoreKindOf>) {
        let (mut nodes, mut kinds) = (Vec::new(), Vec::new());
        self.root.flatten(None, &mut nodes, &mut kinds);
        let spec = CommandSpec {
            nodes,
            description: self.description,
        };
        (spec, kinds)
    }

    /// Registers it; with [`identifier`] or [`snbt_argument`] in it through `register-typed`
    /// (API 0.4.179). What [`long_argument`], [`item_or_tag`] and [`Node::needs`] say goes after it
    /// (API 0.4.229).
    pub fn register(self) -> Result<(), String> {
        let mut rules = Vec::new();
        self.root.rules(&[], &mut rules);
        match self.typed_spec() {
            (spec, kinds) if kinds.is_empty() => register(&spec),
            (spec, kinds) => register_typed(&spec, &kinds),
        }?;
        rules.iter().try_for_each(|(path, rule)| rule.say(path))
    }
}

/// Arguments by name; `None` when the command ran without them or they are of another kind.
impl Invocation {
    pub fn value(&self, name: &str) -> Option<&ArgumentValue> {
        let found = self.arguments.iter().find(|a| a.name == name);
        found.map(|a| &a.value)
    }

    /// Whether the input went through this word: `call.has("list")` for `/homes list`.
    pub fn has(&self, word: &str) -> bool {
        self.path.iter().skip(1).any(|p| p == word)
    }

    /// A word, a text or a block state.
    pub fn text_at(&self, name: &str) -> Option<&str> {
        match self.value(name)? {
            ArgumentValue::Text(text) | ArgumentValue::Block(text) => Some(text),
            _ => None,
        }
    }

    pub fn integer_at(&self, name: &str) -> Option<i32> {
        match self.value(name)? {
            ArgumentValue::Integer(value) => Some(*value),
            _ => None,
        }
    }

    /// The number of a [`long_argument`] (API 0.4.229).
    pub fn long_at(&self, name: &str) -> Option<i64> {
        self.text_at(name)?.parse().ok()
    }

    /// The error of an argument the mod reads itself (API 0.4.229): whoever ran the command sees `why`
    /// and under it what they typed, red from the argument on, with `<--[HERE]`, as for a command the
    /// game cannot read. `return call.wrong("color", "no such color");`
    pub fn wrong<T>(&self, argument: &str, why: impl Into<String>) -> Result<T, String> {
        // Without the place the error still says what is wrong.
        let _ = blame(argument, 0);
        Err(why.into())
    }

    pub fn number_at(&self, name: &str) -> Option<f64> {
        match self.value(name)? {
            ArgumentValue::Number(value) => Some(*value),
            ArgumentValue::Integer(value) => Some((*value).into()),
            _ => None,
        }
    }

    pub fn flag_at(&self, name: &str) -> Option<bool> {
        match self.value(name)? {
            ArgumentValue::Boolean(value) => Some(*value),
            _ => None,
        }
    }

    pub fn players_at(&self, name: &str) -> &[Player] {
        match self.value(name) {
            Some(ArgumentValue::Players(players)) => players,
            _ => &[],
        }
    }

    pub fn player_at(&self, name: &str) -> Option<&Player> {
        self.players_at(name).first()
    }

    pub fn entities_at(&self, name: &str) -> &[Entity] {
        match self.value(name) {
            Some(ArgumentValue::Entities(entities)) => entities,
            _ => &[],
        }
    }

    pub fn block_pos_at(&self, name: &str) -> Option<BlockPos> {
        match self.value(name)? {
            ArgumentValue::BlockPosition(pos) => Some(*pos),
            _ => None,
        }
    }

    pub fn position_at(&self, name: &str) -> Option<Vec3> {
        match self.value(name)? {
            ArgumentValue::Position(position) => Some(*position),
            _ => None,
        }
    }

    pub fn item_at(&self, name: &str) -> Option<&ItemStack> {
        match self.value(name)? {
            ArgumentValue::Item(item) => Some(item),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trees_become_lists_with_parents() {
        let of = literal("of")
            .permission(2)
            .then(argument("who", ArgumentKind::Player).runs());
        let name = argument("name", ArgumentKind::Word)
            .runs()
            .suggest(&["home"]);
        let command = Command::new("homes", "Homes").runs().then(of).then(name);
        let spec = command.spec();
        let nodes: Vec<_> = spec
            .nodes
            .iter()
            .map(|n| (n.name.as_str(), n.parent, n.executes, n.permission))
            .collect();
        assert_eq!(
            nodes,
            [
                ("homes", None, true, 0),
                ("of", Some(0), false, 2),
                ("who", Some(1), true, 0),
                ("name", Some(0), true, 0),
            ]
        );
        assert_eq!(spec.nodes[3].suggestions, ["home"]);
    }

    #[test]
    fn what_is_said_later_knows_its_place() {
        let price = long_argument("price", 0..).runs();
        let set = literal("set")
            .needs("edit")
            .then(item_or_tag("what").then(price));
        let command = Command::new("prices", "Prices").needs("use").then(set);
        let mut rules = Vec::new();
        command.root.rules(&[], &mut rules);
        let rules: Vec<_> = rules
            .into_iter()
            .map(|(path, rule)| (path.join(" "), rule))
            .collect();
        let long = |least, most| Rule::Kind(LaterKind::Long { least, most });
        assert_eq!(
            rules,
            [
                ("prices".to_owned(), Rule::Needs("use".into())),
                ("prices set".into(), Rule::Needs("edit".into())),
                ("prices set what".into(), Rule::Kind(LaterKind::ItemOrTag)),
                ("prices set what price".into(), long(Some(0), None)),
            ]
        );
        let share = number_argument("share", 0.0..=1.0);
        let (least, most) = (Some(0.0), Some(1.0));
        assert_eq!(share.later, Some(LaterKind::Number { least, most }));
        assert_eq!(share.argument, Some(ArgumentKind::Number));
        // The kind the list has stands for whatever is said later.
        let (spec, kinds) = command.typed_spec();
        assert_eq!(spec.nodes[3].argument, Some(ArgumentKind::Word));
        assert!(kinds.is_empty());
        for (node, bounds) in [
            (long_argument("n", ..), (None, None)),
            (long_argument("n", -5..=5), (Some(-5), Some(5))),
            (long_argument("n", 1..10), (Some(1), Some(9))),
        ] {
            let (least, most) = bounds;
            assert_eq!(node.later, Some(LaterKind::Long { least, most }));
        }
    }

    #[test]
    fn arguments_of_more_kinds_are_listed() {
        let command = Command::new("stats", "Stats")
            .then(identifier("material").then(snbt_argument("value").runs()));
        let (spec, kinds) = command.typed_spec();
        assert_eq!(spec.nodes[1].argument, Some(ArgumentKind::Word));
        let kinds: Vec<_> = kinds.iter().map(|k| (k.node, k.kind)).collect();
        assert_eq!(kinds, [(1, MoreKind::Identifier), (2, MoreKind::Snbt)]);
    }
}
