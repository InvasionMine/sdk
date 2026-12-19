//! Vault: a block that holds any number of any item and shows them in a list, as the terminals of
//! storage mods do (`[machines.menu.terminal]`, API 0.4.155). The client draws the list, names the things
//! in the player's language, searches and sorts; this code tells it what there is when a menu opens
//! and what changed after a click, and moves the items between the vault and the player.

use std::collections::BTreeMap;

use tachyon_sdk::api::inventory::BlockRef;
use tachyon_sdk::api::machines::{Ticking, Update, Viewing};
use tachyon_sdk::prelude::*;

/// The slot of a player that is the mouse in an open menu, as `/item` counts them.
const CURSOR: i32 = 499;

/// An item and its components: what makes it another kind than others.
type Kind = (String, String);

/// What a vault holds.
type Content = BTreeMap<Kind, u64>;

#[derive(Default)]
struct Vault {
    /// The kinds the lists have numbers for. The number of a kind is its place, the same in every
    /// list, until the mod stops.
    kinds: Vec<Kind>,
}

/// The data of a vault: a kind in a line. No item and no components have a line break in them.
fn parsed(data: &str) -> Content {
    let lines = data.lines().filter_map(|line| {
        let mut parts = line.splitn(3, ' ');
        let count = parts.next()?.parse().ok()?;
        let item = parts.next()?.to_owned();
        Some(((item, parts.next()?.to_owned()), count))
    });
    lines.collect()
}

fn written(content: &Content) -> String {
    let lines = content.iter().filter(|(_, count)| **count > 0);
    lines
        .map(|((item, components), count)| format!("{count} {item} {components}\n"))
        .collect()
}

fn read(block: &BlockRef) -> Content {
    parsed(&String::from_utf8(machines::data(block)).unwrap_or_default())
}

fn kind_of(stack: &ItemStack) -> Kind {
    (stack.item.clone(), stack.components.clone())
}

fn stack_of((item, components): &Kind, count: u32) -> ItemStack {
    ItemStack {
        item: item.clone(),
        count,
        components: components.clone(),
    }
}

impl Vault {
    /// What the list says about a kind.
    fn row(&mut self, kind: &Kind, count: u64) -> terminals::Row {
        let known = self.kinds.iter().position(|known| known == kind);
        let serial = known.unwrap_or_else(|| {
            self.kinds.push(kind.clone());
            self.kinds.len() - 1
        });
        terminals::Row {
            serial: serial as u32,
            thing: Some(terminals::Thing::Item(stack_of(kind, 1))),
            stored: i64::try_from(count).unwrap_or(i64::MAX),
            requested: 0,
            craftable: false,
        }
    }

    /// Puts so many of a kind in, or takes as many as there are out with `by` below 0: how many
    /// it was. All who look at the vault see it.
    fn change(&mut self, block: &BlockRef, kind: &Kind, by: i64) -> u32 {
        let mut content = read(block);
        let before = content.get(kind).copied().unwrap_or(0);
        let after = before.saturating_add_signed(by);
        if before == after {
            return 0;
        }
        content.insert(kind.clone(), after);
        if let Err(why) = machines::set_data(block, written(&content).as_bytes()) {
            warn!("a vault could not be changed: {why}");
            return 0;
        }
        let row = [self.row(kind, after)];
        for player in machines::viewers(block) {
            // Only what changed: the client keeps the other rows.
            if let Err(why) = terminals::set_rows(&player, false, &row) {
                warn!("{player} sees an old list: {why}");
            }
        }
        before.abs_diff(after) as u32
    }
}

impl Mod for Vault {
    fn start(_: Config) -> Result<Self, String> {
        Ok(Self::default())
    }
}

impl Machines for Vault {
    fn tick_machines(&mut self, _: Vec<Ticking>) -> Vec<Update> {
        Vec::new()
    }
}

impl Menus for Vault {
    fn menus_opened(&mut self, menus: Vec<Viewing>) {
        for viewing in menus {
            let Some(block) = &viewing.menu.block else {
                continue;
            };
            let content = read(block);
            let rows = content.iter().map(|(kind, count)| self.row(kind, *count));
            let rows: Vec<terminals::Row> = rows.collect();
            // A list begins dark, and `afresh` drops what it showed before.
            terminals::set_status(&viewing.player, terminals::Link::Online, 0);
            let mut afresh = true;
            for part in rows.chunks(4096) {
                if let Err(why) = terminals::set_rows(&viewing.player, afresh, part) {
                    warn!("{} sees no list: {why}", viewing.player);
                }
                afresh = false;
            }
        }
    }
}

impl Terminals for Vault {
    fn list_clicked(&mut self, viewing: Viewing, serial: Option<u32>, deed: Deed) {
        let Some(block) = viewing.menu.block else {
            return;
        };
        let player = inventory::Owner::Entity(viewing.player);
        let held = inventory::get(&player, CURSOR).unwrap_or(ItemStack::empty());
        let hold = |stack: &ItemStack| {
            if let Err(why) = inventory::set(&player, CURSOR, stack) {
                warn!("the mouse takes nothing: {why}");
            }
        };
        // With something on the mouse a click puts it away, whatever row it was on.
        let puts = match deed {
            Deed::Whole => held.count,
            Deed::Half | Deed::PutOne => held.count.min(1),
            _ => 0,
        };
        if puts > 0 && !held.is_empty() {
            let stored = self.change(&block, &kind_of(&held), puts.into());
            hold(&held.with_count(held.count - stored));
            return;
        }
        let kind = serial.and_then(|serial| self.kinds.get(serial as usize).cloned());
        let Some(kind) = kind else {
            return;
        };
        let one = stack_of(&kind, 1);
        let most = items::info(&kind.0).map_or(1, |info| info.max_stack_size);
        let there = read(&block).get(&kind).copied().unwrap_or(0);
        let full = there.min(most.into()) as u32;
        let takes = match deed {
            Deed::Whole | Deed::Move => full,
            Deed::Half => full.div_ceil(2),
            Deed::TakeOne if held.is_empty() => full.min(1),
            Deed::TakeOne if held.same_item(&one) && held.count < most => full.min(1),
            _ => 0,
        };
        let taken = self.change(&block, &kind, -i64::from(takes));
        if taken == 0 {
            return;
        }
        if matches!(deed, Deed::Move) {
            // What does not fit into the inventory goes back.
            let left = inventory::insert(&player, &one.with_count(taken)).unwrap_or(taken);
            self.change(&block, &kind, left.into());
            return;
        }
        let held = if held.is_empty() { 0 } else { held.count };
        hold(&one.with_count(held + taken));
    }

    fn put_away(&mut self, viewing: Viewing, _: Option<u32>, stack: ItemStack) -> ItemStack {
        let Some(block) = viewing.menu.block else {
            return stack;
        };
        let stored = self.change(&block, &kind_of(&stack), stack.count.into());
        stack.with_count(stack.count - stored)
    }
}

tachyon_sdk::run!(Vault, machines, menus, terminals);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_written_is_read() {
        let kind = |item: &str, components: &str| (item.to_owned(), components.to_owned());
        let mut content = Content::from([
            (kind("minecraft:stone", ""), 7_000_000_000),
            (kind("minecraft:stone", "{\"a\": \"b c\"}"), 1),
        ]);
        assert_eq!(parsed(&written(&content)), content);
        content.insert(kind("minecraft:dirt", ""), 0);
        assert_eq!(parsed(&written(&content)).len(), 2, "nothing is not kept");
    }
}
