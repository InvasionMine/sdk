//! Commands as a tree, and their arguments by name.

use crate::api::commands::{
    ArgumentKind, ArgumentValue, CommandNode, CommandSpec, Invocation, MoreKind, MoreKindOf,
    register, register_typed,
};
use crate::api::types::{BlockPos, Entity, ItemStack, Player, Vec3};

/// A part of a command: a word ([`literal`]) or an argument ([`argument`]), with what can follow.
#[derive(Debug, Clone)]
pub struct Node {
    name: String,
    argument: Option<ArgumentKind>,
    /// One of the kinds of `register-typed` (API 0.4.179).
    more: Option<MoreKind>,
    runs: bool,
    permission: u8,
    suggestions: Vec<String>,
    children: Vec<Node>,
}

/// A word of a command.
pub fn literal(word: &str) -> Node {
    Node {
        name: word.to_owned(),
        argument: None,
        more: None,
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
    /// (API 0.4.179).
    pub fn register(self) -> Result<(), String> {
        match self.typed_spec() {
            (spec, kinds) if kinds.is_empty() => register(&spec),
            (spec, kinds) => register_typed(&spec, &kinds),
        }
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
    fn arguments_of_more_kinds_are_listed() {
        let command = Command::new("stats", "Stats")
            .then(identifier("material").then(snbt_argument("value").runs()));
        let (spec, kinds) = command.typed_spec();
        assert_eq!(spec.nodes[1].argument, Some(ArgumentKind::Word));
        let kinds: Vec<_> = kinds.iter().map(|k| (k.node, k.kind)).collect();
        assert_eq!(kinds, [(1, MoreKind::Identifier), (2, MoreKind::Snbt)]);
    }
}
