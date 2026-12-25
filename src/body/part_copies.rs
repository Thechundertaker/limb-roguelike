//! Copies of a part template: resized, elemental and organ versions.

use super::*;

/// (original template, the copies made of it).
pub(super) type SizeCopies = Vec<(&'static PartDef, Vec<&'static PartDef>)>;
/// Every copy `resized` has handed out.
pub(super) static SIZE_COPIES: std::sync::Mutex<SizeCopies> = std::sync::Mutex::new(Vec::new());

/// The same part template at another size (floors handoff, section 8:
/// a converted creature's head is raised to suit its new torso). Part
/// templates are statics, so this makes one copy per (template, size)
/// that lives for the rest of the program, and hands the same copy out
/// every time. The copy is the template in every way but `size`: same
/// name, stats, slots, effects and point value. It is not in `ALL_PARTS`
/// (`part_index` is None), which only matters for parts the player grows
/// or upgrades INTO; upgrading FROM it works as for the original.
pub fn resized(def: &'static PartDef, size: i32) -> &'static PartDef {
    keeping_share(def, |def| resized_whole(def, size))
}

fn resized_whole(def: &'static PartDef, size: i32) -> &'static PartDef {
    let mut copies = SIZE_COPIES.lock().unwrap_or_else(|e| e.into_inner());
    // A copy is resized from its original, so copies never chain.
    let original = copies
        .iter()
        .find(|(o, made)| std::ptr::eq(*o, def) || made.iter().any(|c| std::ptr::eq(*c, def)))
        .map_or(def, |(o, _)| *o);
    if original.size == size {
        return original;
    }
    let at = match copies.iter().position(|(o, _)| std::ptr::eq(*o, original)) {
        Some(i) => i,
        None => {
            copies.push((original, Vec::new()));
            copies.len() - 1
        }
    };
    if let Some(c) = copies[at].1.iter().copied().find(|c| c.size == size) {
        return c;
    }
    let copy: &'static PartDef = Box::leak(Box::new(PartDef { size, ..original.clone() }));
    copies[at].1.push(copy);
    copy
}

/// The copies `elemented` has made, looked up by address: a full floor's
/// mutation asks thousands of times, so nothing here walks a list.
#[derive(Default)]
pub(super) struct ElementCopies {
    /// The part each copy was made from, by the copy's address.
    pub(super) origin: std::collections::HashMap<usize, &'static PartDef>,
    /// The copy made of a part for an element, by the part's address.
    pub(super) made: std::collections::HashMap<(usize, Element), &'static PartDef>,
}
/// Every copy `elemented` has handed out.
pub(super) static ELEMENT_COPIES: std::sync::LazyLock<std::sync::Mutex<ElementCopies>> =
    std::sync::LazyLock::new(Default::default);

/// The same part template with another element (elemental damage handoff,
/// section 8: mutation's "element pick" converts parts to the creature's
/// element). Like `resized`, one leaked copy per (template, element),
/// handed out every time, so points stay def-based
/// (`PartDef::point_value` prices the element). The copy is the template
/// in every way but `element`. A copy is always made from the part it
/// first came from, so copies never chain, and asking for that part's own
/// element gives it back. Works on a `resized` copy too (the size stays).
pub fn elemented(def: &'static PartDef, e: Element) -> &'static PartDef {
    keeping_share(def, |def| elemented_whole(def, e))
}

fn elemented_whole(def: &'static PartDef, e: Element) -> &'static PartDef {
    let mut copies = ELEMENT_COPIES.lock().unwrap_or_else(|e| e.into_inner());
    let original = copies.origin.get(&(def as *const PartDef as usize)).copied().unwrap_or(def);
    if original.element == Some(e) {
        return original;
    }
    let key = (original as *const PartDef as usize, e);
    if let Some(c) = copies.made.get(&key) {
        return c;
    }
    let copy: &'static PartDef = Box::leak(Box::new(PartDef { element: Some(e), ..original.clone() }));
    copies.made.insert(key, copy);
    copies.origin.insert(copy as *const PartDef as usize, original);
    copy
}

/// The part an `elemented` copy was made from (the part itself if it is
/// not such a copy).
pub fn unelemented(def: &'static PartDef) -> &'static PartDef {
    let copies = ELEMENT_COPIES.lock().unwrap_or_else(|e| e.into_inner());
    copies.origin.get(&(def as *const PartDef as usize)).copied().unwrap_or(def)
}

/// (template, element, size, copy).
pub(super) type OrganCopies = Vec<(&'static PartDef, Option<Element>, i32, &'static PartDef)>;
/// Every copy `organ_variant` has handed out.
pub(super) static ORGAN_COPIES: std::sync::Mutex<OrganCopies> = std::sync::Mutex::new(Vec::new());

/// The same part template with element `element` and size `size`
/// (consumables, handoff section 7: an organ's affinity or size trait).
/// Like `resized` and `elemented`, one leaked copy per (template, element,
/// size), handed out every time; asking for the template's own element
/// and size gives the template back. Unlike `elemented`, the element may
/// be None (an organ flipping a part to neutral).
pub fn organ_variant(def: &'static PartDef, element: Option<Element>, size: i32) -> &'static PartDef {
    keeping_share(def, |def| organ_variant_whole(def, element, size))
}

fn organ_variant_whole(def: &'static PartDef, element: Option<Element>, size: i32) -> &'static PartDef {
    let mut made = ORGAN_COPIES.lock().unwrap_or_else(|e| e.into_inner());
    // A copy goes back to its template, so copies never chain.
    let base = made.iter().find(|v| std::ptr::eq(v.3, def)).map_or(def, |v| v.0);
    if base.element == element && base.size == size {
        return base;
    }
    if let Some(v) = made.iter().find(|v| std::ptr::eq(v.0, base) && v.1 == element && v.2 == size) {
        return v.3;
    }
    let copy: &'static PartDef = Box::leak(Box::new(PartDef { element, size, ..base.clone() }));
    made.push((base, element, size, copy));
    copy
}

/// How a part template was copied from another one (`copied_from`).
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum PartCopy {
    /// `resized` to this size.
    Size(i32),
    /// `elemented` to this element.
    Element(Element),
    /// `organ_variant` with this element and size.
    Organ(Option<Element>, i32),
    /// `at_share` for a wearer whose mind gives it this much.
    Alien(Share),
    /// `affixed` with these.
    Affixes(AlienAffixes),
}

impl PartCopy {
    /// Make the copy again (the same one, if this program made it before).
    pub fn of(self, def: &'static PartDef) -> &'static PartDef {
        match self {
            PartCopy::Size(size) => resized(def, size),
            PartCopy::Element(e) => elemented(def, e),
            PartCopy::Organ(element, size) => organ_variant(def, element, size),
            PartCopy::Alien(share) => at_share(def, share),
            PartCopy::Affixes(affixes) => affixed(def, affixes),
        }
    }
}

/// The template a copy was made from and how, or None for a template that
/// is not a copy. The original can be a copy itself (a resized head given
/// an element), so a save (`crate::save`) follows this back to a template
/// it can name.
pub fn copied_from(def: &'static PartDef) -> Option<(&'static PartDef, PartCopy)> {
    if let Some(share) = def.alien.filter(|s| *s != Share::Full) {
        return Some((whole_part(def), PartCopy::Alien(share)));
    }
    if let Some((plain, affixes)) = affixes_of(def) {
        return Some((plain, PartCopy::Affixes(affixes)));
    }
    let sizes = SIZE_COPIES.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((o, _)) = sizes.iter().find(|(_, made)| made.iter().any(|c| std::ptr::eq(*c, def))) {
        return Some((o, PartCopy::Size(def.size)));
    }
    let elements = ELEMENT_COPIES.lock().unwrap_or_else(|e| e.into_inner());
    if let (Some(o), Some(e)) = (elements.origin.get(&(def as *const PartDef as usize)), def.element) {
        return Some((o, PartCopy::Element(e)));
    }
    let organs = ORGAN_COPIES.lock().unwrap_or_else(|e| e.into_inner());
    organs.iter().find(|v| std::ptr::eq(v.3, def)).map(|v| (v.0, PartCopy::Organ(v.1, v.2)))
}
