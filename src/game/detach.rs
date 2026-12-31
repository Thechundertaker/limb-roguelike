//! Detaching: the player takes one of their own parts off whole and keeps it
//! (Chig, 2026-12-30). It is a swap with nothing going in: it costs as much,
//! the part starts over at 0% acceptance and its armour stays on it. What hung
//! from it comes loose too, whole.
//!
//! It is no cut, so nothing that answers a cut does (regrowing heads, bone
//! knit, a halo's fall): heads that grow back would otherwise be free parts.

use super::*;

/// Why `part` can't come off `body` whole, if so.
fn refusal(body: &Body, part: PartId) -> Option<String> {
    let Some(p) = body.part(part) else { return Some("That part is gone.".to_string()) };
    let name = p.name();
    if p.is_alien() {
        return Some(format!("You can't detach your {name}: {}.", body::ALIEN_HOLDS));
    }
    let mut after = body.clone();
    let loose = after.sever(part);
    if !after.is_alive() {
        return Some(format!("You can't detach your {name}: that would leave you without a head."));
    }
    // Only the graft room's table takes an alien part off whole.
    let alien = loose.iter().find(|p| p.is_alien())?;
    Some(format!("You can't detach your {name}: the {} would come off with it, and won't let go.", alien.name()))
}

impl Game {
    /// Whether `part` can be detached from the player, and why not.
    pub fn can_detach(&self, part: PartId) -> Result<(), String> {
        let why = refusal(&self.player().body, part);
        why.or_else(|| self.curse_refusal(&Action::Detach { part })).map_or(Ok(()), Err)
    }

    /// `Action::Detach`.
    pub(super) fn detach_own_part(&mut self, part: PartId) -> Result<Option<i32>, String> {
        self.can_detach(part)?;
        let cost = self.detach_cost();
        let loose = self.actors[0].body.sever(part);
        let names: Vec<&str> = loose.iter().map(Part::name).collect();
        if let Some((name, rest)) = names.split_first() {
            let with = if rest.is_empty() { String::new() } else { format!(", and with it your {}", rest.join(", ")) };
            self.message(format!("You detach your {name}{with}. ({})", turns_text(cost / TURN)));
        }
        self.cue_own(Sound::Change(Change::Swap));
        for p in loose {
            self.stash(p);
        }
        self.sync_numbed_part(0);
        self.refresh_grips();
        Ok(Some(cost))
    }

    /// What detaching a part costs now: as much as a swap.
    pub fn detach_cost(&self) -> i32 {
        swap_cost(&self.player().body)
    }
}
