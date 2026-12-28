//! What keys and clicks do on the plain map view.

use super::*;

/// Step the player (or bump-attack), and say what gear lies on the new
/// tile if the rules didn't already. Returns what `player_act` did.
pub(super) fn step(game: &mut Game, dx: i32, dy: i32) -> bool {
    let before = game.player().pos;
    let log_len = game.log.len();
    let acted = game.player_act(Action::Move(dx, dy));
    let pos = game.player().pos;
    if pos != before && game.state == RunState::Playing {
        let gear = game.gear_at(pos);
        let new_msgs = &game.log[log_len.min(game.log.len())..];
        // The rules may announce gear themselves; don't say it twice.
        let told = new_msgs.iter().any(|m| gear.iter().any(|g| m.contains(g.def.name) || m.contains(&g.name())));
        if !gear.is_empty() && !told {
            let msg = gear_here_message(&gear.iter().map(|g| g.label()).collect::<Vec<_>>());
            game.message(msg);
        }
    }
    acted
}

/// "Here: knife, 8 arrows. G picks up, Tab equips." for gear on a tile you step on;
/// past three items it gives a count.
pub(super) fn gear_here_message(labels: &[String]) -> String {
    // GUESS: three names still read at a glance in the log.
    let list = if labels.len() <= 3 { labels.join(", ") } else { format!("{} pieces of gear", labels.len()) };
    format!("Here: {list}. G picks up, Tab equips.")
}

/// The menu of attacks on this creature, or a talk with whoever waits for one.
pub(super) fn attack_menu(game: &mut Game, id: u32) -> Mode {
    if game.hail_first(id) {
        return Mode::Map;
    }
    Mode::Attack(AttackMenu::new(id))
}

/// Keys read in the main loop that the map view needs.
#[derive(Clone, Copy)]
pub(super) struct MapKeys {
    /// Shift is held.
    pub(super) shift: bool,
    /// The stairs key was pressed (`stairs_pressed`).
    pub(super) stairs: bool,
}

/// The stairs were taken: the choice they give, or straight down.
pub(super) fn go_down(game: &mut Game) -> Mode {
    if let Some(two) = game.look_down() {
        return Mode::Stairs(StairsMenu::new(two, game));
    }
    if let Some(stop) = game.next_stop().filter(|_| game.can_go_down()) {
        return Mode::Stairs(StairsMenu::to_stop(stop, game));
    }
    // Off the stairs or with seals left, the rules say why not. With
    // nothing to choose (the tutorial, `--theme=`) it goes down.
    game.player_act(Action::Descend);
    Mode::Map
}

/// A key command on the plain map view, if one was pressed this frame:
/// what it does is done, and the next mode returned.
pub(super) fn map_key_command(
    game: &mut Game,
    hover: Option<(i32, i32)>,
    ranged: &mut RangedMemory,
    keys: MapKeys,
) -> Option<Mode> {
    if keys.stairs {
        // What isn't picked from the boss stays behind, so ask first.
        let picks = PicksScreen::open(game, true).filter(|_| game.on_stairs());
        return Some(picks.map_or_else(|| go_down(game), Mode::Picks));
    }
    if ui::any_pressed(&[KeyCode::Enter, KeyCode::KpEnter]) {
        match game.altar_at(game.player().pos) {
            Some(Some(_)) => return Some(Mode::Shrine(ShrineScreen::new(game))),
            Some(None) => game.refuse("The altar is spent.".to_string()),
            None => {}
        }
        match game.table_at(game.player().pos) {
            Some(true) => return Some(Mode::Table(TableScreen::new(game))),
            Some(false) => game.refuse(game::graft_room::TABLE_USED.to_string()),
            None => {}
        }
        if let Some(screen) = PicksScreen::open(game, false) {
            return Some(Mode::Picks(screen));
        }
    }
    if is_key_pressed(KeyCode::Tab) {
        return Some(Mode::Body(BodyScreen::new()));
    }
    if is_key_pressed(KeyCode::V) || is_mouse_button_pressed(MouseButton::Middle) {
        return Some(match ui::inspect::open_target(game, hover) {
            Ok(id) => Mode::Inspect(InspectScreen::new(id)),
            Err(why) => match PrizeScreen::open(game, hover) {
                Some(screen) => Mode::Prizes(screen),
                None => {
                    game.refuse(why.to_string());
                    Mode::Map
                }
            },
        });
    }
    if is_key_pressed(KeyCode::F) {
        return Some(match game.seen_attackable_enemies().as_slice() {
            [] => {
                game.refuse("There is nothing next to you to attack.".to_string());
                Mode::Map
            }
            [one] => attack_menu(game, *one),
            _ => Mode::ChooseTarget,
        });
    }
    if is_key_pressed(KeyCode::T) {
        return Some(match RangedScreen::open(game, ranged) {
            Ok(screen) => Mode::Ranged(screen),
            Err(why) => {
                game.refuse(why);
                Mode::Map
            }
        });
    }
    if is_key_pressed(KeyCode::G) {
        game.player_act(Action::PickUp);
        return Some(Mode::Map);
    }
    if is_key_pressed(KeyCode::J) {
        return Some(leap_prompt(game));
    }
    if is_key_pressed(KeyCode::B) {
        return Some(Mode::Abilities(AbilitiesScreen::new()));
    }
    if is_key_pressed(KeyCode::I) {
        return Some(Mode::Run(RunInfo::new()));
    }
    if is_key_pressed(KeyCode::L) {
        return Some(Mode::Log(LogScreen::new(game)));
    }
    // Item generation: R reloads a crossbow (Shift+R is a new run), M
    // makes ammo for the held launcher from mulch.
    if !keys.shift && is_key_pressed(KeyCode::R) {
        game.player_act(Action::Reload);
        return Some(Mode::Map);
    }
    if is_key_pressed(KeyCode::M) {
        match game.make_ammo_action() {
            Ok(action) => {
                game.player_act(action);
            }
            Err(why) => game.refuse(why),
        }
        return Some(Mode::Map);
    }
    if let Some(d) = ui::digit_pressed() {
        return Some(ability_key(game, ranged, d as u8 + 1));
    }
    // Use (consumables): Shift+E, as plain E is the up-right direction key.
    if keys.shift && is_key_pressed(KeyCode::E) {
        return Some(use_key(game));
    }
    // A held Shift+E must not repeat as a step up-right.
    if keys.shift && is_key_down(KeyCode::E) {
        return None;
    }
    if let Some((dx, dy)) = direction_pressed() {
        step(game, dx, dy);
        return Some(Mode::Map);
    }
    if wait_pressed(keys.shift) {
        game.player_act(Action::Wait);
        return Some(Mode::Map);
    }
    None
}

/// Shift+E on the map (Use): the body screen with a consumable focused,
/// the first one underfoot, else the first carried one, so its one
/// description line shows before E there uses it. With none, a log line.
pub(super) fn use_key(game: &mut Game) -> Mode {
    match ui::consumable_ui::first_usable(game) {
        Some(source) => Mode::Body(BodyScreen::for_use(game, source)),
        None => {
            game.refuse(ui::consumable_ui::NOTHING_TO_USE.to_string());
            Mode::Map
        }
    }
}

/// J, or a key bound to a leap: the direction prompt, or a log line
/// saying why not (said now rather than after a direction).
pub(super) fn leap_prompt(game: &mut Game) -> Mode {
    match game.leap_wait(game.player()) {
        None if game.leap_disabled() => {
            game.refuse("Your leap is disabled. B: abilities.".to_string());
            Mode::Map
        }
        None => {
            game.refuse("You have nothing to leap with.".to_string());
            Mode::Map
        }
        Some((_, wait)) if wait > 0 => {
            game.refuse(format!("You can leap again in {}.", game::turns_text(wait)));
            Mode::Map
        }
        Some(_) => Mode::Leap,
    }
}

/// A top-row digit on the map: use the ability bound to it. A natural
/// shot or a starfall opens targeting (the same digit fires), a leap or a wall
/// step asks which way, anything else is used now.
pub(super) fn ability_key(game: &mut Game, ranged: &mut RangedMemory, digit: u8) -> Mode {
    let Some(row) = game.ability_for_key(digit) else {
        game.refuse(format!("Nothing is bound to {digit}. B: abilities."));
        return Mode::Map;
    };
    match row.kind {
        game::AbilityKind::Ranged => {
            if let Some(why) = game.ability_blocked(&row) {
                game.refuse(why);
                return Mode::Map;
            }
            match game.natural_shot_part(row.part_name) {
                Some(part) => Mode::Ranged(RangedScreen::aim_natural(game, ranged, part, digit)),
                None => Mode::Map,
            }
        }
        game::AbilityKind::Leap => leap_prompt(game),
        game::AbilityKind::WallStep => match game.wall_step_refusal() {
            Some(why) => {
                game.refuse(why);
                Mode::Map
            }
            None => Mode::WallStep,
        },
        game::AbilityKind::Starfall => match game.ability_blocked(&row) {
            Some(why) => {
                game.refuse(why);
                Mode::Map
            }
            None => Mode::Ranged(RangedScreen::aim_star(game, ranged, Some(digit))),
        },
        kind => {
            game.player_act(Action::Ability { part: row.part_name, kind });
            Mode::Map
        }
    }
}

/// Input on the plain map view. Returns the next mode.
pub(super) fn map_input(
    game: &mut Game,
    walk: &mut Option<AutoWalk>,
    hover: Option<(i32, i32)>,
    ranged: &mut RangedMemory,
    keys: MapKeys,
) -> Mode {
    // Any key command stops a mouse walk.
    if let Some(mode) = map_key_command(game, hover, ranged, keys) {
        *walk = None;
        return mode;
    }
    if is_mouse_button_pressed(MouseButton::Right) {
        let there = hover.and_then(|t| game.seen_actor_at(t)).filter(|a| !a.is_player());
        let near = there.filter(|a| distance(a.pos, game.player().pos) == 1 || game.player_can_reach(a.id));
        if let Some(id) = near.map(|a| a.id) {
            *walk = None;
            return attack_menu(game, id);
        }
    }
    if is_mouse_button_pressed(MouseButton::Left) {
        if let Some(target) = hover {
            let me = game.player().pos;
            if distance(me, target) == 1 {
                *walk = None;
                step(game, target.0 - me.0, target.1 - me.1);
            } else if let Some(path) = game.known_path(me, target) {
                // Only over explored tiles: a click on the dark goes nowhere.
                *walk = Some(AutoWalk { path, seen_at_start: game.restless_enemies(), next_step_at: get_time() });
            }
        }
    }

    // Advance a mouse walk one tile at a time.
    if let Some(w) = walk.as_mut() {
        if get_time() >= w.next_step_at {
            let me = game.player().pos;
            let hp = |game: &Game| game.player().body.parts.iter().map(|p| p.hp).sum::<i32>();
            let hp_before = hp(game);
            let next = w.path.remove(0);
            // Stop rather than attack if something steps into the path. An
            // ally there swaps places.
            let moved = distance(me, next) == 1
                && game.seen_actor_at(next).is_none_or(|a| a.allied())
                && step(game, next.0 - me.0, next.1 - me.1);
            let visible = game.restless_enemies();
            let new_enemy = visible.iter().any(|id| !w.seen_at_start.contains(id));
            w.seen_at_start = visible;
            let hurt = hp(game) < hp_before;
            let threatened = game
                .seen_adjacent_enemies()
                .iter()
                .any(|id| game.actor(*id).is_some_and(|a| !a.allied() && !a.is_at_peace()));
            if !moved || w.path.is_empty() || new_enemy || hurt || threatened || game.state != RunState::Playing {
                if moved && (new_enemy || hurt || threatened) {
                    game.message("You stop walking: something is near.".to_string());
                }
                *walk = None;
            } else {
                w.next_step_at = get_time() + AUTO_STEP_DELAY;
            }
        }
    }
    Mode::Map
}
