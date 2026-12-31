//! The words for how a creature differs from its species.

use super::*;

/// "a, b and c".
pub(super) fn list(items: &[String]) -> String {
    match items {
        [] => String::new(),
        [one] => one.clone(),
        [front @ .., last] => format!("{} and {last}", front.join(", ")),
    }
}

/// What a conversion to `donor` is listed as: its name, then its torso,
/// its kinds of limb and its extras ("dragon scaly torso, legs, fire
/// gland, leather wings and armoured tail"). Appendages go without
/// saying.
pub(super) fn conversion_text(donor: Species, defs: &[&'static PartDef]) -> String {
    let name = donor.name();
    let strip = |d: &PartDef| d.name.strip_prefix(name).map_or(d.name, str::trim_start).to_string();
    let mut items: Vec<String> = Vec::new();
    for d in defs {
        let item = match d.category {
            Category::Structural | Category::Extra => strip(d),
            Category::Limb => plural(d.name.rsplit(' ').next().unwrap_or(d.name)),
            _ => continue,
        };
        if !item.is_empty() && !items.contains(&item) {
            items.push(item);
        }
    }
    format!("{name} {}", list(&items))
}

/// "wings" to "winged", "leg" to "legged", "pouches" to "pouched",
/// "body" to "bodied". A word that already ends in "ed" stays as it is.
pub(super) fn with_ed(noun: &str) -> String {
    let one = if let Some(w) = noun.strip_suffix("ches") {
        format!("{w}ch")
    } else if noun.ends_with('s') && !noun.ends_with("ss") {
        noun[..noun.len() - 1].to_string()
    } else {
        noun.to_string()
    };
    let c: Vec<char> = one.chars().collect();
    let vowel = |ch: char| "aeiou".contains(ch);
    let n = c.len();
    // A short word ending consonant, vowel, consonant doubles its last
    // letter: leg, fur, gut, skin, crop. So do the longer legs and pods.
    let doubles = n >= 3
        && (n <= 4 || one.ends_with("leg") || one.ends_with("pod"))
        && !vowel(c[n - 1])
        && !"wxy".contains(c[n - 1])
        && vowel(c[n - 2])
        && !vowel(c[n - 3]);
    if n > 4 && one.ends_with("ed") {
        one
    } else if one.ends_with('e') {
        format!("{one}d")
    } else if n >= 2 && c[n - 1] == 'y' && !vowel(c[n - 2]) {
        format!("{}ied", &one[..one.len() - 1])
    } else if doubles {
        format!("{one}{}ed", c[n - 1])
    } else {
        format!("{one}ed")
    }
}

/// The word in front of the noun, without an "ed" of its own, so the
/// describing word has only one: "spiked tail" is "spike-tailed", "banded
/// tail" is "band-tailed", "forked tongue" is "fork-tongued".
pub(super) fn without_ed(word: &str) -> String {
    let Some(stem) = word.strip_suffix("ed").filter(|s| s.len() >= 3) else { return word.to_string() };
    let c: Vec<char> = stem.chars().collect();
    let vowel = |ch: char| "aeiou".contains(ch);
    let n = c.len();
    if c[n - 1] == 'l' && !vowel(c[n - 2]) && !"lrw".contains(c[n - 2]) {
        // "buckled" to "buckle".
        format!("{stem}e")
    } else if c[n - 1] == c[n - 2] && !vowel(c[n - 1]) && !"ls".contains(c[n - 1]) {
        // "webbed" to "web".
        stem[..stem.len() - 1].to_string()
    } else if stem.ends_with("dg")
        || "cvz".contains(c[n - 1])
        || (!vowel(c[n - 1]) && !"wxyr".contains(c[n - 1]) && vowel(c[n - 2]) && !vowel(c[n - 3]))
    {
        // "spiked" to "spike", "plated" to "plate", "ridged" to "ridge".
        format!("{stem}e")
    } else {
        stem.to_string()
    }
}

/// Extras whose name does not turn into a describing word by rule.
pub(super) const EXTRA_WORDS: &[(&str, &str)] = &[
    ("antennae", "antennaed"),
    ("ape brow ridge", "heavy-browed"),
    ("crab barnacles", "barnacled"),
    ("heat pits", "heat-sensing"),
    ("hound nose", "keen-nosed"),
    ("hound tongue", "wound-licking"),
    ("echolocation", "echolocating"),
    ("root scream", "screaming"),
    ("strongback", "strong-backed"),
    ("thieving crop", "thieving"),
    ("tymbal", "droning"),
    ("acid membrane", "acid-skinned"),
    ("anticoagulant spit", "blood-thinning"),
    ("bolas", "bolas-slinging"),
    ("cerci", "cerci-tailed"),
    ("fox fire", "fox-fire"),
    ("glow lantern", "glowing"),
    ("head bowl", "bowl-headed"),
    ("lesser gaze", "gazing"),
    ("petrifying gaze", "petrifying"),
    ("shriek", "shrieking"),
    ("spitting fangs", "spitting"),
    ("water spout", "water-spouting"),
    ("forceps", "pincer-tailed"),
    ("fat stores", "fat"),
    ("regrowth stumps", "regrowing"),
    ("dragon fire gland", "fire-breathing"),
    ("urticating hairs", "bristly"),
    ("facial disc", "disc-faced"),
    ("spinnerets", "web-spinning"),
    ("venom stinger", "venomous"),
    ("barbed stinger", "stinging"),
    ("barbed tail", "barb-tailed"),
    ("armoured tail", "armour-tailed"),
    ("curled horns", "curl-horned"),
    ("small dog ears", "dog-eared"),
    ("giant beetle wings", "winged"),
    // Consistency audit, finding 22: names the rules get wrong.
    ("blood-squirting eyes", "blood-squirting"),
    ("bloodless bones", "bloodless"),
    ("blubber", "blubbery"),
    ("bony eyelids", "bony-lidded"),
    ("burrowing hide", "burrowing"),
    ("chest-beat", "chest-beating"),
    ("constricting coils", "constricting"),
    ("digestive saliva", "digesting"),
    ("dullahan neck stump", "stump-necked"),
    ("earthshake steps", "earth-shaking"),
    ("electric organ", "electric"),
    ("endless hunger", "ever-hungry"),
    ("engorging gut", "engorging"),
    ("fire gland", "fire-breathing"),
    ("gilded veneer", "gilded"),
    ("gorging gullet", "gorging"),
    ("ink sac", "ink-squirting"),
    ("knitting marrow", "bone-knitting"),
    ("moulting shell", "moulting"),
    ("nest mother", "nesting"),
    ("puffer sac", "puffing"),
    ("quill-bristled tail", "bristle-tailed"),
    ("rattle", "rattling"),
    ("roaring larynx", "roaring"),
    ("robber's instinct", "robbing"),
    ("septic saliva", "septic-mouthed"),
    ("shapeshifter's skin", "shapeshifting"),
    ("silk gland", "silk-spinning"),
    ("snake-dancer reflexes", "snake-dancing"),
    ("spiderling brood", "brood-carrying"),
    ("stitching kit", "stitching"),
    ("trapdoor", "trapdoor-hiding"),
    ("twin-end knit", "twin-end-knitting"),
    ("venom-proof blood", "venom-proof"),
];

/// Extras named for what they do, by their last word, whatever the rest
/// of the name is (so a renamed or new part still reads right): "agony
/// sting" is "agony-stinging", "boulder hurl" is "boulder-hurling". A
/// word starting with "-" keeps the word in front of it; one without
/// stands alone ("owlbear fury" is "furious"). Every entry is the last
/// word of some part in the catalogue (a test checks: no dead entries).
pub(super) const NOUN_WORDS: &[(&str, &str)] = &[
    ("anger", "angry"),
    ("breath", "-breathing"),
    ("display", "-displaying"),
    ("drool", "-drooling"),
    ("fire", "-fire"),
    ("fury", "furious"),
    ("howl", "-howling"),
    ("hurl", "-hurling"),
    ("lurker", "-lurking"),
    ("roar", "roaring"),
    ("sting", "-stinging"),
    ("sweat", "-sweating"),
    ("toss", "-tossing"),
];

/// Species whose last word is not the animal: "mei long" is not a "long",
/// and a komodo dragon is not a dragon.
pub(super) const ANIMAL_WORDS: &[(&str, &str)] = &[("mei long", "mei-long"), ("komodo dragon", "komodo")];

/// Extras named by the thing alone, whatever kind it is: every pair of
/// wings makes a "winged" creature.
pub(super) const PLAIN_NOUNS: &[&str] = &["wings", "tusks", "antlers", "quills", "spines"];

/// The word a part puts in front of a creature's name: "clawed",
/// "winged", "dragon-legged", "horse-bodied", "long-eared".
pub(crate) fn describing_word(def: &'static PartDef) -> String {
    // The animal itself: "giant stag beetle" is a beetle. A part no
    // species has (human parts) goes by its own first word.
    let animal = match facts().owner(def).map(|s| s.name()) {
        Some(owner) => match ANIMAL_WORDS.iter().find(|(n, _)| *n == owner) {
            Some((_, word)) => word,
            None => owner.rsplit(' ').next().unwrap_or(owner),
        },
        None => def.name.split(' ').next().unwrap_or(def.name),
    };
    let mut words = def.name.rsplit(' ');
    let noun = words.next().unwrap_or(def.name);
    let before = words.next();
    match def.category {
        Category::Structural => format!("{animal}-bodied"),
        Category::Head => format!("{animal}-headed"),
        Category::Limb => format!("{animal}-{}", with_ed(noun)),
        Category::Appendage => {
            if def.name.contains("claw") {
                "clawed".to_string()
            } else if matches!(noun, "pincer" | "talon") {
                with_ed(noun)
            } else {
                format!("{animal}-{}", with_ed(noun))
            }
        }
        Category::Extra => {
            if let Some((_, word)) = EXTRA_WORDS.iter().find(|(n, _)| *n == def.name) {
                return word.to_string();
            }
            match (NOUN_WORDS.iter().find(|(n, _)| *n == noun), before) {
                (Some((_, word)), Some(b)) if word.starts_with('-') => format!("{}{word}", without_ed(b)),
                (Some((_, word)), _) => word.trim_start_matches('-').to_string(),
                (None, Some(b)) if !PLAIN_NOUNS.contains(&noun) => format!("{}-{}", without_ed(b), with_ed(noun)),
                (None, _) => with_ed(noun),
            }
        }
    }
}

/// "two" to "twelve", then digits.
pub(super) fn count_word(n: usize) -> String {
    const WORDS: [&str; 11] =
        ["two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven", "twelve"];
    n.checked_sub(2).and_then(|i| WORDS.get(i)).map_or_else(|| n.to_string(), |w| w.to_string())
}

/// A type's name and change list from what mutation did.
///
/// The name is the species name with a prefix for the biggest change:
/// - more heads than the template: "two-headed rat";
/// - a conversion: the donor's name, "dragon rat" (and both together,
///   "two-headed dragon rat"; `donor_name`);
/// - otherwise the costliest single swapped or added part: "clawed
///   horse", "winged rat", "dragon-legged cat";
/// - and an element pick's element in front of the species or donor
///   name: "fire rat", "winged fire rat", "two-headed fire dragon rat".
///
/// A creature with nothing but starting acceptance keeps its species
/// name. The change list has one line per kind of change, costliest
/// first.
pub(super) fn describe(species: Species, body: &Body, history: &History) -> (&'static str, Vec<String>) {
    let f = facts();
    // (cost, line), in the order the changes are found.
    let mut lines: Vec<(f32, String)> = Vec::new();
    // The costliest single part change, for the name.
    let mut best: Option<(f32, &'static PartDef)> = None;
    let mut consider = |cost: f32, def: &'static PartDef| {
        if def.category != Category::Head && best.is_none_or(|(c, _)| cost > c) {
            best = Some((cost, def));
        }
    };
    if let Some(donor) = history.donor {
        lines.push((f32::INFINITY, f.of(donor).conversion.clone()));
    }
    // Added parts, counted per kind: "+2 crab claws".
    let mut added: Vec<(&'static str, usize, f32)> = Vec::new();
    // Swapped parts, per (was, is): "2 dragon legs in place of rat legs".
    let mut swapped: Vec<(&'static str, &'static str, usize, f32)> = Vec::new();
    for p in &body.parts {
        // Without its element, which has a line of its own.
        let points = f.points(body::unelemented(p.def));
        if history.added.contains(&p.id) {
            consider(points, p.def);
            match added.iter_mut().find(|a| a.0 == p.def.name) {
                Some(a) => {
                    a.1 += 1;
                    a.2 += points;
                }
                None => added.push((p.def.name, 1, points)),
            }
        } else if let Some((_, was)) = history.swapped.iter().find(|(id, _)| *id == p.id) {
            // The element is listed on its own line, not as part of the
            // swap.
            let cost = f.points(body::unelemented(p.def)) - f.points(body::unelemented(was));
            consider(cost, p.def);
            match swapped.iter_mut().find(|s| s.0 == was.name && s.1 == p.def.name) {
                Some(s) => {
                    s.2 += 1;
                    s.3 += cost;
                }
                None => swapped.push((was.name, p.def.name, 1, cost)),
            }
        }
    }
    for (name, n, cost) in added {
        lines.push((cost, if n == 1 { format!("+1 {name}") } else { format!("+{n} {}", plural(name)) }));
    }
    for (was, is, n, cost) in swapped {
        let line = if n == 1 {
            format!("{is} in place of {was}")
        } else {
            format!("{n} {} in place of {}", plural(is), plural(was))
        };
        lines.push((cost, line));
    }
    // Element pick: "fire rat head, rat torso and rat leg", for what the
    // element added to those parts.
    if let Some(e) = history.element {
        let mut names: Vec<String> = Vec::new();
        let mut cost = 0.0;
        for p in body.parts.iter().filter(|p| history.elemented.iter().any(|(id, _)| *id == p.id)) {
            cost += f.points(p.def) - f.points(body::unelemented(p.def));
            names.push(p.def.name.to_string());
        }
        if !names.is_empty() {
            lines.push((cost, format!("{} {}", e.name(), list(&names))));
        }
    }
    let accepted = body.parts.iter().filter(|p| p.acceptance > 0.0).count();
    if accepted > 0 {
        let cost = body.parts.iter().map(acceptance_cost).sum();
        let line = if accepted == 1 {
            "1 part starts partly accepted".to_string()
        } else {
            format!("{accepted} parts start partly accepted")
        };
        lines.push((cost, line));
    }
    // Stable: equal costs stay in the order found.
    lines.sort_by(|a, b| b.0.total_cmp(&a.0));

    let heads = heads(body).count();
    let mut prefix: Vec<String> = Vec::new();
    if heads > f.of(species).heads {
        prefix.push(format!("{}-headed", count_word(heads)));
    }
    if history.donor.is_none() && prefix.is_empty() {
        if let Some((_, def)) = best {
            // A spitting cobra that spits some more is still just that.
            let word = describing_word(def);
            prefix.extend((!starts_with_word(species.name(), &word)).then_some(word));
        }
    }
    // The element goes next to the species (or donor) name: "fire rat",
    // "winged fire rat", "two-headed fire dragon rat". A name that already
    // holds an element word swaps it instead (Chig): a water giant fire
    // ant is a "giant water ant", a fire stone golem a "fire golem". The
    // species' own name goes first, then the donor's.
    let mut own = species.name().to_string();
    let mut donor = history.donor.map(|d| short_name(d).to_string());
    if let Some(e) = history.element {
        if let Some(swapped) = swap_element_word(&own, e) {
            own = swapped;
        } else if let Some(swapped) = donor.as_deref().and_then(|d| swap_element_word(d, e)) {
            donor = Some(swapped);
        } else {
            // Creature batch 3: "stone golem", not "earth golem".
            prefix.push(element_word_for(&own, e).to_string());
        }
    }
    let own = match donor {
        Some(donor) => donor_name(&donor, &own),
        None => own,
    };
    let name = if prefix.is_empty() && own == species.name() {
        species.name()
    } else {
        prefix.push(own);
        intern(&prefix.join(" "))
    };
    (name, lines.into_iter().map(|(_, l)| l).collect())
}
