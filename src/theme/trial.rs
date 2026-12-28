//! The floors under the trial: a chain of them, one way, that no roll at the
//! stairs ever offers. Each has a main machine, and stopping that opens its
//! stairs (Chig). Their rooms are built in `mapgen::trial`, their rules played
//! in `game::trial`.

/// One of the chain's floors, in the order they come.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum TrialFloor {
    /// Belts carry sealed crates in from the dark.
    Receiving,
    /// Strips of floor crush what is on them, on a steady beat.
    MulchWorks,
}

impl TrialFloor {
    pub const ALL: [TrialFloor; 2] = [TrialFloor::Receiving, TrialFloor::MulchWorks];

    /// The floor its stairs lead to.
    pub fn next(self) -> Option<TrialFloor> {
        let at = TrialFloor::ALL.iter().position(|f| *f == self)?;
        TrialFloor::ALL.get(at + 1).copied()
    }

    pub fn name(self) -> &'static str {
        match self {
            TrialFloor::Receiving => "Receiving",
            TrialFloor::MulchWorks => "Mulch Works",
        }
    }

    /// The log line for arriving there. GUESS on the words.
    pub fn arrival(self) -> &'static str {
        match self {
            TrialFloor::Receiving => "Receiving: belts run in from the dark with sealed crates on them.",
            TrialFloor::MulchWorks => {
                "Mulch Works: grinders and filters. Strips of the floor come down on a steady beat."
            }
        }
    }

    /// Its main machine.
    pub fn machine(self) -> &'static str {
        match self {
            TrialFloor::Receiving => "belt drive",
            TrialFloor::MulchWorks => "main grinder",
        }
    }

    /// What else happens when that stops. GUESS on the words.
    pub fn standstill(self) -> &'static str {
        match self {
            TrialFloor::Receiving => "The belts run out and lie still.",
            TrialFloor::MulchWorks => "The crushers stay up.",
        }
    }
}
