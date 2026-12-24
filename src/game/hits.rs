//! Blows the player saw land or miss, for the map to show beside whoever
//! was hit (`ui::hits`). Only a record: nothing here rolls a die or changes
//! how a run plays.

/// What a blow did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HitKind {
    /// Damage to a part (0: armour stopped it).
    Hurt(i32),
    /// The part was sliced clean off.
    Severed,
    /// An element the part feeds on healed it.
    Mended(i32),
    Miss,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hit {
    /// Whom it was aimed at, and where they stood.
    pub actor: u32,
    pub pos: (i32, i32),
    /// The part it landed on, without its species; empty for a miss.
    pub part: String,
    pub kind: HitKind,
}

impl super::Game {
    /// Turn this arena into the fight the "Customise UI" screen shows: you,
    /// a little hurt, with `near` beside you and `far` coming. Nobody plays
    /// it.
    pub fn sample_fight(&mut self, near: super::Species, far: super::Species) {
        use crate::items::{Gear, HELMET, KNIFE};
        use crate::status::{Status, StatusKind};
        self.actors.truncate(1);
        self.actors[0].body = crate::body::human(&mut self.ids);
        let me = self.actors[0].pos;
        for (species, dx) in [(near, 1), (far, 3)] {
            self.add_enemy(species, (me.0 + dx, me.1));
        }
        let hat = Gear::new(self.ids.next(), &HELMET);
        let knife = Gear::new(self.ids.next(), &KNIFE);
        let body = &mut self.actors[0].body;
        // What can't be put on is simply not shown.
        let _ = body.wear(body.parts[0].id, hat);
        if let Some(hand) = body.hands().first().copied() {
            let _ = body.hold(hand, knife);
        }
        for (name, hp) in [("human foot", -1), ("human arm", 2), ("human torso", 11), ("human head", 6)] {
            if let Some(p) = body.parts.iter_mut().find(|p| p.name() == name) {
                p.hp = hp;
                p.disabled = hp < 1;
            }
        }
        self.actors[0].status.add(Status {
            kind: StatusKind::Bleed,
            power: 1,
            turns: 3,
            source: near.name(),
            part: None,
            fresh: false,
            uses: 0,
        });
        self.update_fov();
        (self.score, self.mulch, self.kills) = (12.5, 24, 3);
        for (turn, text) in [
            (40, "The ape comes into view."),
            (40, "Hint: Walk into a creature to attack it. F or right-click to aim."),
            (41, "You punch the ape's torso with your human hand for 3 (71%)."),
            (41, "The ape punches your human foot with its ape hand for 4 (64%). Your human foot is disabled."),
            (42, "Blood runs from your human arm (1)."),
            (42, "Blood runs from your human arm (1)."),
            (42, "You punch at the ape with your human hand and miss (71%)."),
            (42, "The ape punches your human arm with its ape hand for 2 (64%)."),
        ] {
            self.player_turns = turn;
            self.message(text.to_string());
        }
    }
}
