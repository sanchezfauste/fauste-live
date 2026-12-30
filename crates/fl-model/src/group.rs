//! Where the cues of a group are in the list (R152 to R155). Those that are
//! right under it are its block: they are seen inside it, and move with it.
//! A group may also hold cues that are elsewhere, as those of the panel.

use std::collections::HashSet;
use std::sync::Arc;

use crate::scene::Item;
use crate::{Cue, CueId, CueKind, GroupCue, Show};

fn cue(item: &Item) -> Option<&Arc<Cue>> {
    match item {
        Item::Cue(cue) => Some(cue),
        Item::Scene(_) => None,
    }
}

fn group(item: &Item) -> Option<&GroupCue> {
    match &cue(item)?.kind {
        CueKind::Group(group) => Some(group),
        _ => None,
    }
}

/// The first row after the block of the one in `at`.
pub(crate) fn block_end(items: &[Item], at: usize) -> usize {
    let mut end = at.saturating_add(1);
    let Some(held) = items.get(at).and_then(group) else {
        return end;
    };
    while items
        .get(end)
        .and_then(cue)
        .is_some_and(|cue| held.cues.contains(&cue.id))
    {
        end = block_end(items, end);
    }
    end
}

/// Of each row, the rows of the groups that have it in their blocks, the
/// outer one first.
fn holders(items: &[Item]) -> Vec<Vec<usize>> {
    let mut open: Vec<(usize, usize)> = Vec::new();
    let mut all = Vec::with_capacity(items.len());
    for row in 0..items.len() {
        open.retain(|(_, end)| row < *end);
        all.push(open.iter().map(|(at, _)| *at).collect());
        let end = block_end(items, row);
        if end > row + 1 {
            open.push((row, end));
        }
    }
    all
}

/// The groups that would have in their blocks what is put before the row
/// `at`, the outer one first. The end of a block is out of it.
fn around(items: &[Item], at: usize) -> Vec<usize> {
    let groups = 0..at.min(items.len());
    groups.filter(|row| at < block_end(items, *row)).collect()
}

/// A jump goes in no group (R110), nor one in order in another (R97).
fn takes(into: &Item, what: &Item) -> bool {
    let (Some(into), Some(what_cue)) = (group(into), cue(what)) else {
        return false;
    };
    let in_order = |group: Option<&GroupCue>| group.is_some_and(|group| group.order.is_some());
    !matches!(what_cue.kind, CueKind::GoTo(_)) && !(into.order.is_some() && in_order(group(what)))
}

/// Those of these cues that no other of them has in its block.
pub(crate) fn tops(items: &[Item]) -> Vec<CueId> {
    let held = holders(items);
    let rows = items.iter().zip(held).filter(|(_, held)| held.is_empty());
    rows.filter_map(|(item, _)| cue(item).map(|cue| cue.id))
        .collect()
}

fn change_group(items: &mut [Item], row: usize, change: impl FnOnce(&mut GroupCue)) {
    if let Some(Item::Cue(cue)) = items.get_mut(row)
        && matches!(cue.kind, CueKind::Group(_))
        && let CueKind::Group(group) = &mut Arc::make_mut(cue).kind
    {
        change(group);
    }
}

/// Puts rows before the one in `at`. In the block of a group they become its
/// own; if one of them cannot, all go after the block. `into`: a group that
/// takes them although it is its end.
pub(crate) fn put(items: &mut Vec<Item>, mut at: usize, new: Vec<Item>, into: Option<CueId>) {
    at = at.min(items.len());
    let row_of = |id: CueId| {
        let mut rows = items.iter();
        rows.position(|item| cue(item).is_some_and(|cue| cue.id == id))
    };
    let mut holders = around(items, at);
    if let Some(into) = into.and_then(row_of)
        && !holders.contains(&into)
    {
        holders.push(into);
    }
    let own = tops(&new);
    let mut holder = None;
    while let Some(row) = holders.pop() {
        let fits = |item: &Item| match cue(item) {
            Some(cue) if !own.contains(&cue.id) => true,
            _ => items.get(row).is_some_and(|group| takes(group, item)),
        };
        if new.iter().all(fits) {
            holder = Some(row);
            break;
        }
        at = block_end(items, row);
    }
    items.splice(at..at, new);
    if let Some(row) = holder {
        change_group(items, row, |group| {
            for id in own {
                if !group.cues.contains(&id) {
                    group.cues.push(id);
                }
            }
        });
        order_as_seen(items, row);
    }
}

/// The cues of a block go in the order in which they are seen. The others
/// of the group keep their places among them.
fn order_as_seen(items: &mut [Item], row: usize) {
    let mut seen = Vec::new();
    let (mut at, end) = (row.saturating_add(1), block_end(items, row));
    while at < end {
        seen.extend(items.get(at).and_then(cue).map(|cue| cue.id));
        at = block_end(items, at);
    }
    let own: HashSet<CueId> = seen.iter().copied().collect();
    let mut seen = seen.into_iter();
    change_group(items, row, |group| {
        for id in group.cues.iter_mut().filter(|id| own.contains(id)) {
            if let Some(next) = seen.next() {
                *id = next;
            }
        }
    });
}

/// Takes some cues from their rows, each group with its block, and out of
/// the groups where they were seen.
pub(crate) fn take(items: &mut Vec<Item>, ids: &[CueId]) -> Vec<Item> {
    let mut left_groups: Vec<(usize, CueId)> = Vec::new();
    let mut moves = vec![false; items.len()];
    for (row, held) in holders(items).into_iter().enumerate() {
        let Some(id) = items.get(row).and_then(cue).map(|cue| cue.id) else {
            continue;
        };
        let goes_with_its_group = held.iter().any(|row| moves.get(*row) == Some(&true));
        if goes_with_its_group || ids.contains(&id) {
            if let Some(moves) = moves.get_mut(row) {
                *moves = true;
            }
            if let Some(holder) = held.last().filter(|_| !goes_with_its_group) {
                left_groups.push((*holder, id));
            }
        }
    }
    for (row, id) in left_groups {
        change_group(items, row, |group| group.cues.retain(|cue| *cue != id));
    }
    let mut taken = Vec::new();
    let mut moves = moves.into_iter();
    items.retain(|item| {
        let goes = moves.next().unwrap_or(false);
        if goes {
            taken.push(item.clone());
        }
        !goes
    });
    taken
}

impl Show {
    /// Each cue that is seen in a group, with that group.
    pub(crate) fn held(&self) -> HashSet<(CueId, CueId)> {
        let items = self.items();
        let id = |row: usize| items.get(row).and_then(cue).map(|cue| cue.id);
        let held = holders(&items).into_iter().enumerate();
        held.filter_map(|(row, held)| Some((id(row)?, id(*held.last()?)?)))
            .collect()
    }

    /// With what was between them gone, cues that a group held apart are in its
    /// block, and go in the order in which they are seen (R155). The groups
    /// that no other cue came into stay as they are.
    pub(crate) fn order_what_met(&mut self, before: &HashSet<(CueId, CueId)>) {
        let now = self.held();
        let groups: HashSet<CueId> = now.difference(before).map(|(_, group)| *group).collect();
        if groups.is_empty() {
            return;
        }
        let mut items = self.items();
        for row in 0..items.len() {
            let is_one = |cue: &Arc<Cue>| groups.contains(&cue.id);
            if items.get(row).and_then(cue).is_some_and(is_one) {
                order_as_seen(&mut items, row);
            }
        }
        self.set_items(items);
    }

    /// How many groups have each row of the list in their blocks, and the
    /// inner one of them.
    pub fn blocks(&self) -> Vec<(usize, Option<CueId>)> {
        let items = self.items();
        let id = |row: &usize| items.get(*row).and_then(cue).map(|cue| cue.id);
        let held = holders(&items).into_iter();
        held.map(|held| (held.len(), held.last().and_then(id)))
            .collect()
    }

    /// The group in whose block a cue is.
    pub fn holder(&self, cue: CueId) -> Option<CueId> {
        let row = self.cue_row(cue)?;
        self.blocks().get(row)?.1
    }

    /// The first row after a cue, and after all its block if it is a group.
    pub fn cue_end(&self, cue: CueId) -> Option<usize> {
        Some(block_end(&self.items(), self.cue_row(cue)?))
    }

    /// These cues, and those that move with them, in the order of the list.
    pub fn with_blocks(&self, ids: &[CueId]) -> Vec<CueId> {
        let taken = take(&mut self.items(), ids);
        taken.iter().filter_map(cue).map(|cue| cue.id).collect()
    }

    /// The cues of a group that are rows of the list and are not seen in any
    /// group: GO fires them with it, and again in their rows (R161).
    pub fn elsewhere(&self, group: CueId) -> Vec<CueId> {
        let around = self.outermost(group);
        let is_out = |id: &CueId| {
            let jumps = matches!(self.cue(*id).map(|cue| &cue.kind), Some(CueKind::GoTo(_)));
            let is_free = self.cue_row(*id).is_some() && self.holder(*id).is_none();
            is_free && !jumps && *id != around
        };
        self.held_by(group).into_iter().filter(is_out).collect()
    }

    /// What is put into a group so that it shows all that it can, in the order
    /// in which it fires it.
    pub fn to_bring(&self, group: CueId) -> Vec<CueId> {
        let out = self.elsewhere(group);
        let is_in = |id: &CueId| out.contains(id) || self.holder(*id) == Some(group);
        self.held_by(group).into_iter().filter(is_in).collect()
    }

    fn held_by(&self, group: CueId) -> Vec<CueId> {
        match self.cue(group).map(|cue| &cue.kind) {
            Some(CueKind::Group(group)) => group.cues.clone(),
            _ => Vec::new(),
        }
    }

    /// The outer group in whose block a cue is, or itself.
    pub fn outermost(&self, mut id: CueId) -> CueId {
        while let Some(holder) = self.holder(id) {
            id = holder;
        }
        id
    }
}
