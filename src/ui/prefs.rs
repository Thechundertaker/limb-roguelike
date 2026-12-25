//! What the player wants on screen: the order of the sidebar's sections,
//! what is hidden, and the text size. Chosen on the "Customise UI" screen
//! (`ui::customise`), kept in the settings file, and read by the drawing
//! code through `get`.

use std::cell::Cell;

/// One enum with a settings-file key, a label and a line of explanation
/// for each variant. Never change a key: a saved choice would be lost.
macro_rules! choices {
    ($(#[$doc:meta])* $enum:ident { $($name:ident, $key:literal, $label:literal, $about:literal;)* }) => {
        $(#[$doc])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum $enum { $($name),* }

        impl $enum {
            pub const ALL: [$enum; [$($enum::$name),*].len()] = [$($enum::$name),*];

            pub fn key(self) -> &'static str {
                match self { $($enum::$name => $key),* }
            }

            pub fn label(self) -> &'static str {
                match self { $($enum::$name => $label),* }
            }

            pub fn about(self) -> &'static str {
                match self { $($enum::$name => $about),* }
            }

            fn bit(self) -> u32 {
                1 << self as u32
            }

            fn parse(key: &str) -> Option<$enum> {
                Self::ALL.into_iter().find(|c| c.key() == key)
            }
        }
    };
}

choices! {
    /// A section of the sidebar, in the order they start in.
    Section {
        Floor, "floor", "Floor and stairs", "The floor's name, whether the stairs are open, who lives there.";
        Score, "score", "Score, mulch and kills", "Your score, the mulch you carry and your kills.";
        Turn, "turn", "Turn and seed", "How many turns you have played, and the run's seed.";
        Stats, "stats", "Body stats", "Speed, evasion, size, accuracy and vision.";
        Elements, "elements", "Elements", "Your affinities, and what you are weak to and resist.";
        Statuses, "statuses", "Statuses", "Poison, bleeding and anything else acting on you.";
        Carrying, "carrying", "Carrying", "Whether you can carry, and how much you do.";
        Abilities, "abilities", "Abilities", "The abilities on your number keys.";
        Threats, "threats", "In range of you", "Ranged attacks that can hit you now, or soon.";
        Heads, "heads", "Head health", "A health bar for each head. Lose the last one and you die.";
        Parts, "parts", "Your parts", "Every body part and its health.";
        Gear, "gear", "Gear", "What you hold, wear and carry, and what you can throw or fire.";
        Mouse, "mouse", "In view / under the mouse", "The tile you point at, or else the creatures you can see.";
        Keys, "keys", "Keys", "The line that says where to find the list of keys.";
    }
}

choices! {
    /// Something else that can be hidden.
    Show {
        HealthBars, "health_bars", "Health bars", "The bar under each creature on the map.";
        Hits, "hits", "Hits on the map", "The damage, the part hit and misses, beside whoever was hit.";
        Outlines, "outlines", "Outlines", "The outline round creatures you can attack.";
        SealMarks, "seal_marks", "Seal corners", "The gold corner on a guardian that carries a seal.";
        TurnMarks, "turn_marks", "Turn numbers", "Which turn each message belongs to.";
        Repeats, "repeats", "Join repeated lines", "One line with a count, instead of the same line many times.";
        HintLine, "hint_line", "Hints on their own line", "Hints at the bottom of the log, out of the way of messages.";
        BodyStats, "body_stats", "Your stats", "Speed, evasion, accuracy and the rest, under your body.";
        BodyAttacks, "body_attacks", "Your attacks", "Every attack you have, under your body.";
        BodyMessage, "body_message", "Latest message", "The last message, over the keys.";
        BodyAccept, "body_accept", "Acceptance", "How far each part is accepted.";
        BodyTraits, "body_traits", "Traits and attacks", "What each part can do, beside it.";
    }
}

/// The text sizes to pick from, in percent.
pub const TEXT_SIZES: [u32; 4] = [100, 125, 150, 200];

const SECTIONS: usize = Section::ALL.len();

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Prefs {
    /// Every section once, top to bottom, the hidden ones too.
    pub sections: [Section; SECTIONS],
    hidden_sections: u32,
    hidden: u32,
    /// Text size in percent, one of `TEXT_SIZES`.
    pub text_size: u32,
}

impl Default for Prefs {
    fn default() -> Prefs {
        Prefs { sections: Section::ALL, hidden_sections: 0, hidden: 0, text_size: 100 }
    }
}

impl Prefs {
    pub fn has(&self, section: Section) -> bool {
        self.hidden_sections & section.bit() == 0
    }

    pub fn shows(&self, what: Show) -> bool {
        self.hidden & what.bit() == 0
    }

    /// The same with everything on the body screen shown.
    pub fn with_body_shown(mut self) -> Prefs {
        for what in [Show::BodyStats, Show::BodyAttacks, Show::BodyMessage, Show::BodyAccept, Show::BodyTraits] {
            self.hidden &= !what.bit();
        }
        self
    }

    pub fn toggle_section(&mut self, section: Section) {
        self.hidden_sections ^= section.bit();
    }

    pub fn toggle(&mut self, what: Show) {
        self.hidden ^= what.bit();
    }

    /// Move the section at `from` to `to`, sliding those between along.
    pub fn move_section(&mut self, from: usize, to: usize) {
        if from >= SECTIONS || to >= SECTIONS {
            return;
        }
        if from < to {
            self.sections[from..=to].rotate_left(1);
        } else {
            self.sections[to..=from].rotate_right(1);
        }
    }

    /// The settings file's lines: the sections in order, a '-' before a
    /// hidden one; what else is hidden; the text size.
    pub fn serialize(&self) -> String {
        let sections: Vec<String> =
            self.sections.iter().map(|s| format!("{}{}", if self.has(*s) { "" } else { "-" }, s.key())).collect();
        let hidden: Vec<&str> = Show::ALL.into_iter().filter(|s| !self.shows(*s)).map(Show::key).collect();
        format!("sidebar={}\nhide={}\ntext_size={}\n", sections.join(","), hidden.join(","), self.text_size)
    }

    /// Take one line of the settings file, if it is one of these. Names
    /// this version doesn't know are skipped, and a section the line
    /// doesn't name (a new one) goes after the one it follows by default.
    pub fn parse_line(&mut self, key: &str, value: &str) {
        let names = || value.split(',').map(str::trim);
        match key {
            "sidebar" => {
                let mut order: Vec<Section> = Vec::new();
                self.hidden_sections = 0;
                for name in names() {
                    let Some(section) = Section::parse(name.trim_start_matches('-')) else { continue };
                    if order.contains(&section) {
                        continue;
                    }
                    order.push(section);
                    if name.starts_with('-') {
                        self.hidden_sections |= section.bit();
                    }
                }
                for (i, section) in Section::ALL.into_iter().enumerate() {
                    if !order.contains(&section) {
                        let before = i.checked_sub(1).and_then(|p| order.iter().position(|s| *s == Section::ALL[p]));
                        order.insert(before.map_or(0, |p| p + 1), section);
                    }
                }
                self.sections.copy_from_slice(&order);
            }
            "hide" => self.hidden = names().filter_map(Show::parse).fold(0, |bits, s| bits | s.bit()),
            "text_size" => {
                if let Some(size) = value.trim().parse().ok().filter(|s| TEXT_SIZES.contains(s)) {
                    self.text_size = size;
                }
            }
            _ => {}
        }
    }
}

thread_local! {
    static CURRENT: Cell<Prefs> = Cell::new(Prefs::default());
}

/// The choices in force, for the drawing code.
pub fn get() -> Prefs {
    CURRENT.with(Cell::get)
}

/// Put `prefs` in force: every frame loop does, before it draws.
pub fn set(prefs: Prefs) {
    CURRENT.with(|c| c.set(prefs));
}

/// Whether something that can be hidden is shown.
pub fn shows(what: Show) -> bool {
    get().shows(what)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(text: &str) -> Prefs {
        let mut p = Prefs::default();
        for line in text.lines() {
            let (k, v) = line.split_once('=').unwrap();
            p.parse_line(k, v);
        }
        p
    }

    #[test]
    fn looking_at_a_creature_shows_the_whole_body_screen() {
        let mut p = Prefs::default();
        p.toggle(Show::BodyAttacks);
        p.toggle(Show::Hits);
        let q = p.with_body_shown();
        assert!(q.shows(Show::BodyAttacks) && !q.shows(Show::Hits));
        assert!(!p.shows(Show::BodyAttacks));
    }

    #[test]
    fn choices_survive_the_settings_file() {
        let mut p = Prefs::default();
        assert_eq!(parse(&p.serialize()), p);
        p.move_section(10, 0);
        p.move_section(1, 13);
        p.toggle_section(Section::Turn);
        p.toggle(Show::Hits);
        p.text_size = 125;
        assert_eq!(p.sections[0], Section::Parts);
        assert_eq!(p.sections[13], Section::Floor);
        let back = parse(&p.serialize());
        assert_eq!(back, p);
        assert!(!back.has(Section::Turn) && !back.shows(Show::Hits) && back.shows(Show::HealthBars));
        assert_eq!(back.text_size, 125);
    }

    #[test]
    fn a_file_from_another_version_keeps_every_section_once() {
        // Unknown and repeated names are dropped; missing sections come
        // back after the one they normally follow.
        let p = parse("sidebar=gear,moon,-floor,gear\nhide=sun,hits\ntext_size=7");
        assert_eq!(&p.sections[..3], &[Section::Gear, Section::Mouse, Section::Keys]);
        assert_eq!(p.sections[3], Section::Floor);
        assert_eq!(p.sections[4], Section::Score);
        assert!(!p.has(Section::Floor));
        for s in Section::ALL {
            assert_eq!(p.sections.iter().filter(|x| **x == s).count(), 1, "{s:?}");
        }
        assert!(!p.shows(Show::Hits));
        assert_eq!(p.text_size, 100);
        // Nonsense leaves the usual screen.
        assert_eq!(parse("sidebar=\nhide=").sections, Section::ALL);
    }
}
