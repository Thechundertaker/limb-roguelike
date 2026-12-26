//! The aliens' language in play: what the player makes of alien names,
//! effects, attacks and speech, by their mind and by how far a part they
//! wear is accepted (Chig). How the text looks is `alien_script`.
//!
//! `Game::read_alien_parts` puts the text on the parts themselves
//! (`Part::read_as`), so every line and screen that asks a part for its
//! name gets it as the player reads it.

use super::*;
use crate::alien_script::{Reading, Weight};
use crate::body::{AlienText, PartDef};

/// An alien template's effects in plain words.
fn effects_of(def: &PartDef) -> String {
    let attack = def.attack.as_ref().map(|a| a.verb.to_string());
    let shot = def.ranged.as_ref().map(|r| r.verb.to_string());
    let effects = def.extra.iter().map(|e| e.describe());
    attack.into_iter().chain(shot).chain(effects).collect::<Vec<_>>().join(", ")
}

/// What a part made from this template reads as. An affix tells what the part
/// does, so it weighs more than the rest of the name.
pub(super) fn alien_text(def: &'static PartDef, reading: Reading) -> &'static AlienText {
    let whole = body::whole_part(def);
    let plain = body::without_affixes(def).name;
    let affix = whole.name.strip_suffix(plain).unwrap_or_default();
    let name = reading.read(affix, Weight::Heavy) + &reading.read(plain, Weight::Light);
    let effects = reading.read(&effects_of(whole), Weight::Heavy);
    let intern = crate::mutate::intern;
    // Leaked: a part's reading changes a few dozen times a run at most, and
    // a pointer keeps every other part small.
    Box::leak(Box::new(AlienText { name: intern(&name), effects: intern(&effects), reading }))
}

impl Game {
    /// How the player reads what isn't a part they wear.
    pub(super) fn alien_reading(&self) -> Reading {
        Reading::new(self.seed, self.player().body.intelligence_tier())
    }

    /// What an alien says or writes, as the player reads it.
    pub fn in_alien_script(&self, text: &str) -> String {
        self.alien_reading().read(text, Weight::Heavy)
    }

    /// The verb of a blow or shot in the log ("claws"), and the one that
    /// leads to its target ("claws at"). An alien part's are as unreadable
    /// as the part.
    pub(super) fn attack_verbs(&self, att: usize, atk: &Attack) -> (String, String) {
        let by = &self.actors[att];
        let verb = if by.is_player() { atk.verb.to_string() } else { third_person(atk.verb) };
        let shown = by.body.attack_text(atk, &verb);
        let at = toward(&verb).strip_prefix(&verb).map_or(String::new(), str::to_string);
        let aimed = format!("{shown}{at}");
        (shown, aimed)
    }

    /// What a row's ability is called, as unreadable as the part it is of.
    pub fn ability_name(&self, row: &AbilityRow) -> String {
        let name = row.kind.name();
        self.player().body.part(row.part).map_or_else(|| name.to_string(), |p| p.as_read(name))
    }

    /// Give every alien part in the run its name and effects as the player
    /// reads them now, and junk with them. Called wherever the player's mind, how far a part is
    /// accepted or the parts around them may have changed.
    pub(crate) fn read_alien_parts(&mut self) {
        self.read_alien_names();
        self.read_junk();
        let reading = self.alien_reading();
        let mut texts: Vec<(&'static PartDef, &'static AlienText)> = Vec::new();
        self.each_part(&mut |p, worn| {
            if !p.is_alien() {
                return;
            }
            let reading = if worn { reading.accepted(p.acceptance) } else { reading };
            if p.read_as.is_some_and(|t| t.reading == reading) {
                return;
            }
            let made = texts.iter().find(|(def, t)| std::ptr::eq(*def, p.def) && t.reading == reading);
            let text = made.map_or_else(|| alien_text(p.def, reading), |(_, t)| *t);
            texts.push((p.def, text));
            p.read_as = Some(text);
        });
    }

    /// Every part the player could be shown, and whether they wear it: worn,
    /// carried, lying about, remembered, on a boss they can pick from.
    fn each_part(&mut self, see: &mut dyn FnMut(&mut Part, bool)) {
        for (i, a) in self.actors.iter_mut().enumerate() {
            a.body.parts.iter_mut().for_each(|p| see(p, i == 0));
        }
        let lying = self.floor.iter_mut().map(|(_, p)| p);
        let seen = self.last_seen.iter_mut().flat_map(|m| m.parts_mut());
        let picks = self.boss.iter_mut().flat_map(|b| &mut b.picks).flat_map(|p| p.best.body.parts.iter_mut());
        lying.chain(self.inventory.iter_mut()).chain(seen).chain(picks).for_each(|p| see(p, false));
    }
}
