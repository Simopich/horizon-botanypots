//! Unit tests verifying 1:1 parity with Botany Pots 21.1.44 (LGPL-2.1-only).

use crate::catalog::{
    CROPS, POT_BLOCK_PATHS, POT_INTERACTIONS, SOILS, crop_accepts_soil, find_crop_by_seed,
    find_interaction, find_soil,
};
use crate::config::{DEFAULT_CONFIG_TOML, GameplayConfig};
use crate::rules::{
    BONE_MEAL_MAX_TICKS, BONE_MEAL_MIN_TICKS, DEFAULT_BONEMEAL_COOLDOWN,
    POST_HARVEST_GROW_COOLDOWN, PotState, PotType, apply_fertilizer_growth, comparator_level,
    determine_roll_count, required_growth_ticks, total_yield,
};

#[test]
fn catalog_matches_botany_pots_21_1_44_counts() {
    assert_eq!(POT_BLOCK_PATHS.len(), 183);
    assert_eq!(SOILS.len(), 51);
    assert_eq!(CROPS.len(), 73);
    assert_eq!(POT_INTERACTIONS.len(), 6);
    assert_eq!(
        POT_BLOCK_PATHS
            .iter()
            .filter(|p| PotType::from_block_path(p) == Some(PotType::Hopper))
            .count(),
        61
    );
    assert_eq!(
        POT_BLOCK_PATHS
            .iter()
            .filter(|p| PotType::from_block_path(p) == Some(PotType::Waxed))
            .count(),
        61
    );
    assert_eq!(
        POT_BLOCK_PATHS
            .iter()
            .filter(|p| PotType::from_block_path(p) == Some(PotType::Basic))
            .count(),
        61
    );
}

#[test]
fn growth_ticks_formula_matches_helpers_java() {
    let cfg = GameplayConfig::default();
    // Plain dirt (0.0 mod): floor(1200 / 1.0) == 1200
    assert_eq!(required_growth_ticks(1200, 0.0, 0, 0.0, &cfg), 1200);
    // Farmland (+0.10 mod): floor(1200 / 1.1) == 1090
    let farmland = find_soil("minecraft:farmland").expect("farmland");
    assert_eq!(
        required_growth_ticks(1200, farmland.growth_modifier, 0, 0.0, &cfg),
        1090
    );
    // Efficiency V (+0.25) + farmland (+0.10): floor(1200 / 1.35) == 888
    assert_eq!(
        required_growth_ticks(1200, farmland.growth_modifier, 5, 0.0, &cfg),
        888
    );
    // Config global_growth_modifier = 2.0: floor(1200 / 2.0) == 600
    let fast = GameplayConfig::parse("global_growth_modifier = 2.0\nefficiency_growth_modifier = 0.10");
    assert_eq!(required_growth_ticks(1200, 0.0, 0, 0.0, &fast), 600);
    assert_eq!(required_growth_ticks(1200, 0.0, 5, 0.0, &fast), 480);
    // Untrusted zero/negative modifier never divides by zero or panics
    let bad = GameplayConfig {
        global_growth_modifier: -5.0,
        ..GameplayConfig::default()
    };
    assert!(required_growth_ticks(1200, 0.0, 0, 0.0, &bad) > 0);
}

#[test]
fn yield_and_roll_count_edges() {
    assert!((total_yield(1.0, 1.0, 0.0, 0.0) - 1.0).abs() < 1e-6);
    assert!((total_yield(1.0, 1.0, 0.25, 0.5) - 1.75).abs() < 1e-6);
    assert_eq!(determine_roll_count(1.0, 0.5), 1);
    assert_eq!(determine_roll_count(1.75, 0.74), 2);
    assert_eq!(determine_roll_count(1.75, 0.76), 1);
    assert_eq!(determine_roll_count(0.0, 0.0), 0);
    assert_eq!(determine_roll_count(-1.0, 0.0), 0);
    assert_eq!(determine_roll_count(f32::NAN, 0.0), 0);
}

#[test]
fn bonemeal_respects_range_margin_and_cooldown() {
    // Low RNG -> min 400
    assert_eq!(
        apply_fertilizer_growth(0.0, 1200, 0, 0.0, BONE_MEAL_MIN_TICKS, BONE_MEAL_MAX_TICKS),
        Some(400.0)
    );
    // High RNG -> max 600
    assert_eq!(
        apply_fertilizer_growth(0.0, 1200, 0, 0.9999, BONE_MEAL_MIN_TICKS, BONE_MEAL_MAX_TICKS),
        Some(600.0)
    );
    // Capped at required - 20 (1180)
    assert_eq!(
        apply_fertilizer_growth(1000.0, 1200, 0, 0.5, BONE_MEAL_MIN_TICKS, BONE_MEAL_MAX_TICKS),
        Some(1180.0)
    );
    // Cannot bonemeal once at/past cap, on cooldown, or if required <= 20
    assert_eq!(
        apply_fertilizer_growth(1180.0, 1200, 0, 0.5, BONE_MEAL_MIN_TICKS, BONE_MEAL_MAX_TICKS),
        None
    );
    assert_eq!(
        apply_fertilizer_growth(0.0, 1200, DEFAULT_BONEMEAL_COOLDOWN, 0.5, BONE_MEAL_MIN_TICKS, BONE_MEAL_MAX_TICKS),
        None
    );
    assert_eq!(
        apply_fertilizer_growth(0.0, 20, 0, 0.5, BONE_MEAL_MIN_TICKS, BONE_MEAL_MAX_TICKS),
        None
    );
}

#[test]
fn basic_hopper_and_waxed_tick_cycles() {
    // Basic pot grows to maturity and waits for manual harvest
    let mut basic = PotState::new(PotType::Basic);
    for _ in 0..10 {
        let out = basic.tick(true, true, 10, 20);
        assert!(!out.harvested);
    }
    assert!(basic.can_harvest(true, true, 10));
    assert_eq!(basic.comparator_level, 15);
    assert_eq!(basic.grow_cooldown, POST_HARVEST_GROW_COOLDOWN);

    // Hopper pot auto-harvests and resets growth, exporting on interval
    let mut hopper = PotState::new(PotType::Hopper);
    let mut harvested = 0;
    let mut exported = 0;
    for _ in 0..40 {
        let out = hopper.tick(true, true, 10, 20);
        if out.harvested {
            harvested += 1;
        }
        if out.should_export {
            exported += 1;
        }
    }
    assert!(harvested >= 2);
    assert!(exported >= 2);

    // Waxed pot stays frozen forever
    let mut waxed = PotState::new(PotType::Waxed);
    let out = waxed.tick(true, true, 10, 20);
    assert!(!out.harvested);
    assert!(!waxed.can_harvest(true, true, 10));
    assert!(!waxed.can_bonemeal());
}

#[test]
fn crop_soil_and_interactions_match_recipes() {
    let wheat = find_crop_by_seed("minecraft:wheat_seeds").expect("wheat");
    assert!(crop_accepts_soil(wheat, "minecraft:dirt"));
    assert!(crop_accepts_soil(wheat, "minecraft:farmland"));
    assert!(!crop_accepts_soil(wheat, "minecraft:sand"));

    let cactus = find_crop_by_seed("minecraft:cactus").expect("cactus");
    assert!(crop_accepts_soil(cactus, "minecraft:sand"));
    assert!(!crop_accepts_soil(cactus, "minecraft:dirt"));

    let nether_wart = find_crop_by_seed("minecraft:nether_wart").expect("nether_wart");
    assert!(crop_accepts_soil(nether_wart, "minecraft:soul_sand"));

    let kelp = find_crop_by_seed("minecraft:kelp").expect("kelp");
    assert!(crop_accepts_soil(kelp, "minecraft:water_bucket"));

    let sculk = find_crop_by_seed("minecraft:sculk").expect("sculk");
    assert_eq!(sculk.grow_time, 2400);
    assert!(crop_accepts_soil(sculk, "minecraft:sculk_catalyst"));

    let obsidian = find_interaction("minecraft:water_bucket", "minecraft:lava_bucket").expect("obsidian");
    assert_eq!(obsidian.new_soil, "minecraft:obsidian");

    let rooted = find_interaction("minecraft:iron_hoe", "minecraft:rooted_dirt").expect("rooted");
    assert_eq!(rooted.new_soil, "minecraft:dirt");
    assert_eq!(rooted.extra_drop, Some("minecraft:hanging_roots"));

    let path = find_interaction("minecraft:diamond_shovel", "minecraft:grass_block").expect("path");
    assert_eq!(path.new_soil, "minecraft:dirt_path");
}

#[test]
fn config_and_state_roundtrip_clamp_safely() {
    let def = GameplayConfig::parse(DEFAULT_CONFIG_TOML);
    assert_eq!(def, GameplayConfig::default());

    let clamped = GameplayConfig::parse(
        "global_growth_modifier = -9\ndamage_harvest_tool = false\nefficiency_growth_modifier = 999\nhopper_export_interval_ticks = 0\n",
    );
    assert!((clamped.global_growth_modifier - 0.01).abs() < 1e-6);
    assert!(!clamped.damage_harvest_tool);
    assert!((clamped.efficiency_growth_modifier - 10.0).abs() < 1e-6);
    assert_eq!(clamped.hopper_export_interval_ticks, 1);

    let mut st = PotState::new(PotType::Hopper);
    st.growth_time = 642.5;
    st.comparator_level = 9;
    st.grow_cooldown = 3;
    st.export_cooldown = 14;
    st.bonemeal_cooldown = 2;
    let encoded = st.encode();
    let decoded = PotState::decode(PotType::Hopper, &encoded);
    assert_eq!(decoded, st);

    // Malformed / hostile input never panics
    let safe = PotState::decode(PotType::Basic, "gt=NaN;cl=99;gc=-4;ec=abc;bc=9999");
    assert_eq!(safe.comparator_level, 15);
    assert_eq!(safe.grow_cooldown, 0);
    assert_eq!(safe.bonemeal_cooldown, 200);
}

#[test]
fn comparator_bounds() {
    assert_eq!(comparator_level(0.0, 1200), 0);
    assert_eq!(comparator_level(1.0, 1200), 1);
    assert_eq!(comparator_level(600.0, 1200), 7);
    assert_eq!(comparator_level(1200.0, 1200), 15);
    assert_eq!(comparator_level(1500.0, 1200), 15);
}

#[test]
fn renderer_gui_efficiency_and_drops_v02() {
    use crate::catalog::crop_block_display_id_from_seed;
    use crate::rules::{
        SoilDisplay, crop_block_display, crop_render_scale, extra_harvest_drops,
        gui_slot_positions, parse_efficiency_level_from_nbt_debug, resolve_soil_display,
        visual_growth_stage,
    };

    // Visual growth stage quantization (0..=8)
    assert_eq!(visual_growth_stage(0.0, 1200, false), 0);
    assert_eq!(visual_growth_stage(600.0, 1200, false), 4);
    assert_eq!(visual_growth_stage(1200.0, 1200, false), 8);
    assert_eq!(visual_growth_stage(0.0, 1200, true), 8);

    // 3D soil resolution (buckets -> fluid boxes)
    assert_eq!(
        resolve_soil_display("minecraft:water_bucket"),
        SoilDisplay::Fluid("minecraft:water", Some(0xFF3F_76E4))
    );
    assert_eq!(
        resolve_soil_display("minecraft:lava_bucket"),
        SoilDisplay::Fluid("minecraft:lava", None)
    );
    assert_eq!(
        resolve_soil_display("minecraft:powder_snow_bucket"),
        SoilDisplay::Block("minecraft:powder_snow")
    );
    assert_eq!(
        resolve_soil_display("minecraft:farmland"),
        SoilDisplay::Block("minecraft:farmland")
    );

    // Crop 3D block & age mapping + scale
    assert_eq!(crop_block_display_id_from_seed("minecraft:wheat_seeds"), "wheat");
    assert_eq!(crop_block_display_id_from_seed("minecraft:melon_seeds"), "melon");
    assert_eq!(crop_block_display_id_from_seed("minecraft:pumpkin_seeds"), "pumpkin");
    assert_eq!(crop_block_display("wheat"), ("minecraft:wheat".to_owned(), Some(7)));
    assert_eq!(crop_block_display("beetroots"), ("minecraft:beetroots".to_owned(), Some(3)));
    assert!((crop_render_scale(0.0) - 0.24).abs() < 1e-6);
    assert!((crop_render_scale(1.0) - 0.72).abs() < 1e-6);

    // Multi-drop iconic crops
    assert_eq!(extra_harvest_drops("wheat"), &[("minecraft:wheat_seeds", 1)]);
    assert_eq!(extra_harvest_drops("melon"), &[("minecraft:melon_slice", 2)]);

    // Efficiency level parsing from NBT debug text
    assert_eq!(parse_efficiency_level_from_nbt_debug("{}"), 0);
    assert_eq!(
        parse_efficiency_level_from_nbt_debug("{\"minecraft:efficiency\": Int(5)}"),
        5
    );

    // Exact BotanyPotMenu.java slot layout
    let basic_slots = gui_slot_positions(false);
    assert_eq!(basic_slots[0], Some([80.0, 48.0]));
    assert_eq!(basic_slots[1], Some([80.0, 22.0]));
    assert_eq!(basic_slots[2], None);
    let hopper_slots = gui_slot_positions(true);
    assert_eq!(hopper_slots[0], Some([44.0, 48.0]));
    assert_eq!(hopper_slots[1], Some([44.0, 22.0]));
    assert_eq!(hopper_slots[2], Some([18.0, 35.0]));
    assert_eq!(hopper_slots[3], Some([80.0, 17.0]));
    assert_eq!(hopper_slots[14], Some([134.0, 53.0]));
}
