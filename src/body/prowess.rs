//! What a body does better than its parts would: the two conquerors
//! (`conqueror_builder`) fight above anything they are made of. A bigger budget
//! only buys an alien HP, and deep in a run hardly a blow of its own lands on
//! the player.

/// Everybody else has none.
#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Prowess {
    /// More damage with every attack, as a share.
    pub damage: f32,
    pub accuracy: i32,
    pub speed: i32,
}
