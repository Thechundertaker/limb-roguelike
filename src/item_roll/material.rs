//! What an item is made of.

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Material {
    // Worked (deeper floors favour later ones).
    Wood,
    Bronze,
    Iron,
    Steel,
    // Creature.
    Bone,
    Chitin,
    Horn,
    Tooth,
    Scale,
    Hide,
    Shell,
}

/// What a material changes (handoff "Materials").
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MaterialFx {
    pub damage: i32,
    pub accuracy: i32,
    /// Attack size.
    pub attack_size: i32,
    /// Weapons of size 2 and up get this much lighter (wood -1).
    pub lighter: i32,
    /// Damage against a body of size 4 and up (horn).
    pub vs_big_damage: i32,
    /// The weapon becomes sharp (chitin edge, tooth).
    pub sharp: bool,
    pub protection: i32,
    pub evasion: i32,
    pub speed: i32,
    pub durability: f32,
}

impl Material {
    pub const WORKED: [Material; 4] = [Material::Wood, Material::Bronze, Material::Iron, Material::Steel];
    pub const CREATURE: [Material; 7] = [
        Material::Bone,
        Material::Chitin,
        Material::Horn,
        Material::Tooth,
        Material::Scale,
        Material::Hide,
        Material::Shell,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Material::Wood => "wood",
            Material::Bronze => "bronze",
            Material::Iron => "iron",
            Material::Steel => "steel",
            Material::Bone => "bone",
            Material::Chitin => "chitin",
            Material::Horn => "horn",
            Material::Tooth => "fang",
            Material::Scale => "scale",
            Material::Hide => "hide",
            Material::Shell => "shell",
        }
    }

    /// Item adjective: "wooden club", "bronze knife".
    pub fn adjective(self) -> &'static str {
        match self {
            Material::Wood => "wooden",
            m => m.name(),
        }
    }

    pub fn is_worked(self) -> bool {
        Material::WORKED.contains(&self)
    }

    /// Weapon side of the materials table (handoff "Materials", GUESS).
    pub fn weapon_fx(self) -> MaterialFx {
        let base = MaterialFx { durability: 1.0, ..MaterialFx::default() };
        match self {
            Material::Wood => MaterialFx { damage: -1, lighter: 1, durability: 0.6, ..base },
            Material::Bronze => base,
            Material::Iron => MaterialFx { damage: 1, durability: 1.3, ..base },
            Material::Steel => MaterialFx { damage: 1, accuracy: 1, durability: 1.6, ..base },
            Material::Bone => MaterialFx { damage: 1, durability: 0.8, ..base },
            Material::Chitin => MaterialFx { sharp: true, ..base },
            Material::Horn => MaterialFx { accuracy: 1, vs_big_damage: 1, durability: 1.2, ..base },
            Material::Tooth => MaterialFx { sharp: true, damage: 1, durability: 0.7, ..base },
            Material::Scale => MaterialFx { durability: 1.0, ..base },
            Material::Hide => MaterialFx { durability: 0.8, ..base },
            Material::Shell => MaterialFx { accuracy: -1, attack_size: 1, durability: 1.5, ..base },
        }
    }

    /// Armour side of the materials table (handoff "Materials", GUESS).
    pub fn armour_fx(self) -> MaterialFx {
        let base = MaterialFx { durability: 1.0, ..MaterialFx::default() };
        match self {
            Material::Wood => MaterialFx { protection: -1, durability: 0.6, ..base },
            Material::Bronze => base,
            Material::Iron => MaterialFx { durability: 1.3, ..base },
            Material::Steel => MaterialFx { protection: 1, durability: 1.6, ..base },
            Material::Bone => MaterialFx { durability: 0.8, ..base },
            Material::Chitin => MaterialFx { protection: 1, ..base },
            Material::Horn => MaterialFx { durability: 1.2, ..base },
            Material::Tooth => MaterialFx { durability: 0.7, ..base },
            Material::Scale => MaterialFx { protection: 1, evasion: 1, ..base },
            Material::Hide => MaterialFx { speed: 5, durability: 0.8, ..base },
            Material::Shell => MaterialFx { protection: 2, speed: -5, durability: 1.5, ..base },
        }
    }

    /// One line for tooltips and the encyclopedia.
    pub fn describe(self) -> &'static str {
        match self {
            Material::Wood => "Worked. Weapons: -1 damage, one size lighter if size 2 or more. Armour: -1 protection. Durability x0.6.",
            Material::Bronze => "Worked. The base stats. Durability x1.",
            Material::Iron => "Worked. Weapons: +1 damage. Durability x1.3.",
            Material::Steel => "Worked. Weapons: +1 damage, +1 accuracy. Armour: +1 protection. Durability x1.6.",
            Material::Bone => "Creature. Weapons: +1 damage. Durability x0.8.",
            Material::Chitin => "Creature. Weapons: a sharp edge. Armour: +1 protection.",
            Material::Horn => "Creature. Weapons: +1 accuracy, +1 damage against size 4 and up. Durability x1.2.",
            Material::Tooth => "Creature. Weapons: become sharp, +1 damage. Durability x0.7.",
            Material::Scale => "Creature. Armour: +1 protection, +1 evasion.",
            Material::Hide => "Creature. Armour: +5 speed. Durability x0.8.",
            Material::Shell => "Creature. Weapons: -1 accuracy, +1 attack size. Armour: +2 protection, -5 speed. Durability x1.5.",
        }
    }

    /// Weights of the worked materials on `floor` (GUESS): wood fades
    /// out, iron and steel grow.
    pub fn worked_weights(floor: u32) -> [i32; 4] {
        let f = floor.max(1) as i32 - 1;
        [(40 - 5 * f).max(5), (35 - 2 * f).max(10), 20 + 3 * f, 5 + 3 * f]
    }
}
