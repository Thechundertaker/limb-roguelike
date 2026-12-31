//! Cross-module tests, one file per feature, review or audit. Unit tests
//! that only touch one module stay in that module's own `mod tests`.
//! None of this is compiled into the game.

mod docs_tests;
// The tutorial and contextual hints.
mod tutorial_tests;
mod edge_tests;
mod fingerprint_tests;
pub(crate) mod snapshot;
mod b2_strike_tests;
mod design5_tests;
mod gear_tests;
mod ai_tests;
mod floor_tests;
mod last_seen_tests; // what remembered tiles show
mod review_tests;
mod inspect_tests;
mod run_info_tests; // the run screen's records, one letter per floor, the seal mark
mod slot_tests;
mod sound_tests; // the cues a turn leaves for `audio`
mod lightning_tests;
mod limb_tests;
mod single_type_tests;
mod single_type2_tests;
mod charnel_house_tests;
mod paradise_tests;
mod warren_tests;
mod webs_tests;
mod jungle_tests;
mod subtype_tests;
mod terrain_tests;
mod stairs_choice_tests; // the two floors on offer at the stairs
mod boss_floor_tests;
mod drawn_out_tests;
mod boss_gimmick_tests;
mod review2_tests;
mod status5_tests;
mod extras_pass_tests;
mod mutation_extras_tests;
mod b2_special_tests;
mod b2_gaps_tests;
mod t3_species_tests;
mod t3_ai_tests;
mod cluster_tests;
mod regrown_slot_tests;
mod extras_review_tests;
mod review3_tests;
mod review4_tests;
mod audit_bugs_tests;
mod audit_mundane_tests;
mod audit_fantastic_tests;
mod audit_dinos_tests;
mod audit_engine_tests;
mod audit_price_tests;
mod pcr_ui_tests;
mod pcr_combat_tests;
mod pcr_allies_tests;
mod pcr_stealth_tests;
mod pcr_review_tests;
mod el_damage_tests;
mod el_status_tests;
mod el_data_tests;
mod el_mutation_tests;
mod el_ui_tests;
mod el_review_tests;
mod consumable_effects_tests;
mod consumable_spawn_tests;
mod consumable_ui_tests;
mod consumable_review_tests;
mod part_rules_tests;
mod names_tests;
mod group_tests;
// Creature batch 3 (arthropods): the corroding bite.
mod b3_corrode_tests;
mod b3_tongue_tests;
// Creature batch 3, shared rules (src/game/grips_and_rising.rs).
mod b3_rules_tests;
mod b3_hex_tests; // creature batch 3 humanoids
mod b3_split_tests; // creature batch 3 oddities
mod b3_undead_tests;
mod item_curse_tests;
mod b4_t3_notice_tests;
mod save_tests;
mod special_room_tests;
mod graft_room_tests;
mod detach_tests;
mod subtype_floors_2_tests;
mod bug_hunt_fix_tests;
mod alien_part_tests;
mod strange_rules_tests;
mod alien_affix_tests;
mod alien_fighter_tests;
mod alien_fight_tests;
mod alien_sound_tests;
mod ending_tests;
mod final_offer_tests;
mod open_war_tests;
mod ship_tests;
mod core_tests;
mod trial_tests;
mod junk_tests;
mod prison_tests;
mod confluence_tests;
