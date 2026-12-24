//! The body as rows for the screens that list it.

use super::*;

impl Body {
    /// Display order: the body list always starts at a head and walks the
    /// tree outward from it as an undirected graph (so for a human: head,
    /// then the torso it hangs from, then the torso's other parts). Each
    /// part's own slots come first, empty ones shown under it, and the part
    /// it hangs from (if that is further from the head) comes last. Parts
    /// not connected to the starting head follow at the end.
    pub fn rows(&self) -> Vec<BodyRow> {
        let mut rows = Vec::new();
        let mut seen = HashSet::new();
        let mut starts: Vec<PartId> = self.display_head().into_iter().collect();
        // Leftovers: other roots first, then anything else (a cycle can't
        // happen, but nothing is ever left out).
        starts.extend(self.parts.iter().filter(|p| self.holder_of(p.id).is_none()).map(|p| p.id));
        starts.extend(self.parts.iter().map(|p| p.id));
        for start in starts {
            if !seen.contains(&start) {
                self.push_rows(start, None, 0, &mut seen, &mut rows);
            }
        }
        rows
    }

    /// The head the body list starts from: the root if it is a head,
    /// otherwise the living head closest to its root (any head if none is
    /// alive), or failing that the first root part. A root head wins even
    /// at 0 HP, since everything hangs from it.
    pub(super) fn display_head(&self) -> Option<PartId> {
        let depth = |mut id: PartId| {
            let mut d = 0;
            while let Some((h, _)) = self.holder_of(id) {
                id = h;
                d += 1;
                if d > self.parts.len() {
                    break;
                }
            }
            d
        };
        self.parts
            .iter()
            .filter(|p| p.category() == Category::Head)
            .min_by_key(|p| {
                let d = depth(p.id);
                (d != 0, p.hp <= 0, d)
            })
            .map(|p| p.id)
            .or_else(|| self.parts.iter().find(|p| self.holder_of(p.id).is_none()).map(|p| p.id))
    }

    pub(super) fn push_rows(
        &self,
        id: PartId,
        from: Option<PartId>,
        depth: usize,
        seen: &mut HashSet<PartId>,
        rows: &mut Vec<BodyRow>,
    ) {
        seen.insert(id);
        rows.push(BodyRow::Part { id, depth });
        let Some(part) = self.part(id) else { return };
        for (slot, child) in part.slots.iter().enumerate() {
            match child {
                Some(c) if Some(*c) == from || seen.contains(c) => {}
                Some(c) => self.push_rows(*c, Some(id), depth + 1, seen, rows),
                None => rows.push(BodyRow::EmptySlot { holder: id, slot, depth: depth + 1 }),
            }
        }
        if let Some((h, _)) = self.holder_of(id) {
            if Some(h) != from && !seen.contains(&h) {
                self.push_rows(h, Some(id), depth + 1, seen, rows);
            }
        }
    }

    /// The rows a collapsible list shows when the parts in `collapsed` are
    /// folded: everything under a folded part (deeper rows right after it)
    /// is hidden. Each row says whether it has anything under it, i.e.
    /// whether it gets a fold arrow.
    pub fn tree_rows(&self, collapsed: &HashSet<PartId>) -> Vec<TreeRow> {
        let rows = self.rows();
        let mut out = Vec::with_capacity(rows.len());
        let mut i = 0;
        while i < rows.len() {
            let row = rows[i].clone();
            let depth = row.depth();
            let has_children =
                matches!(row, BodyRow::Part { .. }) && rows.get(i + 1).is_some_and(|r| r.depth() > depth);
            let folded = has_children && matches!(row, BodyRow::Part { id, .. } if collapsed.contains(&id));
            out.push(TreeRow { row, has_children, collapsed: folded });
            i += 1;
            if folded {
                while rows.get(i).is_some_and(|r| r.depth() > depth) {
                    i += 1;
                }
            }
        }
        out
    }

    /// "(empty limb slot)", or "(empty slot)" when the slot's kind is unknown.
    pub fn empty_slot_label(&self, holder: PartId, slot: usize) -> String {
        match self.slot_kind(holder, slot) {
            Some(kind) => format!("(empty {} slot)", kind.name()),
            None => "(empty slot)".to_string(),
        }
    }
}
