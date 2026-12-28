//! The texts of the last cutscene, for each intelligence tier from the lowest
//! (Chig's stories; the words are Chig's to change).

use super::SCREENS;

const TEXTS: [[&str; SCREENS]; 4] = [
    [
        "It is warm. You push in until there is no outside.",
        "The belts stop. The hammers stop. For a while the trial is quiet.",
        "Then it starts again, and it is different. The creatures still change. Now something is choosing how.",
        "The ones who watch don't mind. The fights have never been so bloody.",
        "It needs more prisoners, so they send more. When the cells are empty they ask who would like to go. There is a queue.",
        "Nobody notices how few come back. World after world goes quiet, and the trial grows another floor. It is still hungry.",
    ],
    [
        "The heart of the place opens, and you climb in. It asks what you want.",
        "You want more. You don't know more of what. It doesn't ask again.",
        "The game is over. The walls go soft, then the floors, then everyone standing on them. It is all grey, and it is all you.",
        "By morning there is no world under you. There is only you, in the shape of one.",
        "Ships come to look. Then they are you as well.",
        "It has been a week. A large part of the sky is you now. You still want more. You have forgotten what the question was.",
    ],
    [
        "You put both hands into the core. It fights you, and you learn it the way you learned everything down here, by losing until you don't.",
        "You switch off the last of the trial and fold what is left around you, until it is small enough to carry.",
        "You don't remember the way home. You remember that it was blue. That is enough.",
        "You settle where the water is deepest, and listen. Far above you a fever breaks. An old wound closes. Somebody who lost a hand wakes up with two.",
        "Years later the empire remembers a backwater with one line in its records, and sends a fleet to collect. It finds a people it can't break, because whatever it breaks grows back.",
        "The ships go home. On a beach, a child picks up a shell and holds it to one ear. You say hello.",
    ],
    [
        "The core asks what you are. You answer, and it stops being a question.",
        "You look for the place where you end and it begins. There isn't one.",
        "Every floor lies open to you: each creature, each wound, each way it could have gone. You see your own path down, and how narrow it was.",
        "You have every shape there is. You begin to see the ones there have never been.",
        "You could end the empire, or mend it. You could wake every world it burned. You could begin again from a single cell, and do it all differently.",
        "Nothing you have ever been was this large, or this free. You haven't decided yet. There is no hurry.",
    ],
];

pub fn text(tier: u32, screen: usize) -> &'static str {
    let texts = &TEXTS[tier.clamp(1, TEXTS.len() as u32) as usize - 1];
    texts[screen.min(SCREENS - 1)]
}
