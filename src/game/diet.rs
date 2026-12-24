//! Species type for temperament rolls (enemy AI handoff, 2026-12-15):
//! every species is prey, neutral or a predator. All classes GUESS, set
//! in the roster rows; `docs/creatures.md` lists them.

pub use crate::creatures::roster::Diet;

impl Diet {
    #[cfg(test)]
    pub fn name(self) -> &'static str {
        match self {
            Diet::Prey => "prey",
            Diet::Neutral => "neutral",
            Diet::Predator => "predator",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::Species;

    #[test]
    fn every_species_has_a_type_and_all_three_are_used() {
        let count = |d: Diet| Species::ALL.iter().filter(|s| s.diet() == d).count();
        // Every species has exactly one of the three diets.
        assert_eq!(count(Diet::Prey) + count(Diet::Neutral) + count(Diet::Predator), Species::ALL.len());
        assert!(count(Diet::Prey) >= 20 && count(Diet::Neutral) >= 20 && count(Diet::Predator) >= 20);
        assert_eq!(Species::Rabbit.diet(), Diet::Prey);
        assert_eq!(Species::Tortoise.diet(), Diet::Neutral);
        assert_eq!(Species::Wolf.diet(), Diet::Predator);
        assert_eq!(Diet::Prey.name(), "prey");
    }
}
