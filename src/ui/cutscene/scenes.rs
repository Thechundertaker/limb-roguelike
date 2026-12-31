//! The texts of the last cutscene, for each intelligence tier from the lowest
//! (Chig's stories; the words are Chig's to change).

use super::SCREENS;

const TEXTS: [[&str; SCREENS]; 4] = [
    [
        "It is warm inside. You press deeper until nothing is left outside your skin.",
        "The belts grind to a halt. The hammers fall still. For a quiet spell, the whole place sleeps.",
        "Then it wakes up changed. The beasts still twist and remake themselves, only now a hunger is steering them.",
        "The watchers above don't care. The fights have never been this wet with blood.",
        "It wants more meat, so they ship more down. When the holding cells run dry, they ask for volunteers. The line stretches out of sight.",
        "Nobody counts how few return. One by one, worlds go dark and silent, and the trial carves another floor. It is still hungry.",
    ],
    [
        "The heart of the trial splits open, and you crawl inside. It asks what you want.",
        "More, you tell it. You aren't sure more of what. It doesn't ask a second time.",
        "The walls soften like wet clay, then the floors, then everyone still standing on them. Everything runs grey, and everything becomes you.",
        "By morning there isn't a world beneath your feet anymore. Just you, curled into the shape of one.",
        "Ships arrive to investigate. Soon they're part of you too.",
        "A week later, a vast stretch of the sky is you now. You still want more, though you've forgotten what the question ever was.",
    ],
    [
        "You plunge both hands into the core. It fights back hard, so you learn it the way you learned everything down here: bleed, adapt, and refuse to let go.",
        "You shut down the last of the machinery and fold the remnants close around yourself until the whole thing is small enough to carry.",
        "You've forgotten the coordinates for home. Only that it was blue. That turns out to be enough.",
        "You sink to the deepest trench on Earth and listen. Far above, a fever breaks. An old scar seals shut. Someone who went to sleep missing a hand wakes up flexing two.",
        "Years later the empire remembers a forgotten backwater from a single ledger line and sends a fleet to collect. They find a planet they can't crush, because what they break simply grows back.",
        "In the end, the ships turn around. On a quiet beach, a child picks up a shell and presses it to an ear. You say hello.",
    ],
    [
        "The core asks what you are. By the time you answer, the question no longer makes sense.",
        "You search for the seam where you end and the machine begins. There isn't one.",
        "Every floor unfolds before you: every creature, every scar, every fork a run might have taken. You trace your own descent and marvel at how thin the margin was.",
        "You hold every shape that has ever lived, and for the first time, you can picture the shapes that haven't.",
        "You could burn the empire down, or remake it. You could rekindle every world it hollowed out. You could start over from a single cell and build it all another way.",
        "You have never been this vast, or this completely free. You haven't decided what comes next. There is no hurry.",
    ],
];

pub fn text(tier: u32, screen: usize) -> &'static str {
    let texts = &TEXTS[tier.clamp(1, TEXTS.len() as u32) as usize - 1];
    texts[screen.min(SCREENS - 1)]
}
