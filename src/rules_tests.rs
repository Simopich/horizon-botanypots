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
    assert_eq!(CROPS.len(), 92);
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
    assert!((crop_render_scale(0.0) - 0.40).abs() < 1e-6);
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

#[test]
fn all_nine_saplings_and_propagule_work_with_skyblock_drops() {
    use crate::rules::{crop_render_scale_for, extra_harvest_drops};

    let cases = [
        ("minecraft:oak_sapling", "minecraft:oak_log", true),
        ("minecraft:spruce_sapling", "minecraft:spruce_log", false),
        ("minecraft:birch_sapling", "minecraft:birch_log", false),
        ("minecraft:jungle_sapling", "minecraft:jungle_log", false),
        ("minecraft:acacia_sapling", "minecraft:acacia_log", false),
        ("minecraft:dark_oak_sapling", "minecraft:dark_oak_log", true),
        ("minecraft:cherry_sapling", "minecraft:cherry_log", false),
        ("minecraft:pale_oak_sapling", "minecraft:pale_oak_log", false),
        ("minecraft:mangrove_propagule", "minecraft:mangrove_log", false),
    ];
    for (seed, log, has_apple) in cases {
        let crop = find_crop_by_seed(seed).unwrap_or_else(|| panic!("missing {seed}"));
        assert_eq!(crop.primary_drop, log);
        assert!(crop_accepts_soil(crop, "minecraft:dirt"));
        assert!(crop_accepts_soil(crop, "minecraft:grass_block"));
        assert!(!crop_accepts_soil(crop, "minecraft:sand"));
        let extras = extra_harvest_drops(crop.id);
        assert!(extras.iter().any(|(id, n)| *id == seed && *n >= 1));
        assert!(extras.iter().any(|(id, n)| *id == "minecraft:stick" && *n >= 1));
        assert_eq!(
            extras.iter().any(|(id, _)| *id == "minecraft:apple"),
            has_apple
        );
    }

    // Cube crops stay inside the 0.625 inner pot cavity; saplings scale 0.40..=0.72.
    assert!(crop_render_scale_for("melon", 1.0) <= 0.625);
    assert!(crop_render_scale_for("pumpkin", 1.0) <= 0.625);
    assert!((crop_render_scale_for("oak_sapling", 0.0) - 0.40).abs() < 1e-6);
    assert!((crop_render_scale_for("oak_sapling", 1.0) - 0.72).abs() < 1e-6);
}

#[test]
fn fake_host_sapling_grows_harvests_syncs_clears_and_exports_to_chest() {
    use mod_api::prelude::ItemsHost;
    use mod_api::testing::FakeHost;
    use mod_api::{
        BlockEntityPart, BlockEntityTickEvent, BlockEntityTickReply, BlockEntityUpdateTagEvent,
        Compound, Direction, HostTransaction, ITEMS, Identifier, ItemResource, ItemStack,
        ModBlockEntity, ModBlockEntityView, ServerHost, Tag, move_resources,
    };

    use crate::pot::BotanyPotPart;
    use crate::rules::{SEED_SLOT, SLOT_COUNT, SOIL_SLOT, STORAGE_START};

    let mut host = FakeHost::new();
    let item_names = [
        "minecraft:dirt",
        "minecraft:oak_sapling",
        "minecraft:oak_log",
        "minecraft:stick",
        "minecraft:apple",
        "minecraft:oak_leaves",
    ];
    let ids: Vec<Identifier> = item_names
        .iter()
        .map(|s| Identifier::parse(s).unwrap())
        .collect();
    host.registries.resolve_items(ids).unwrap();

    let key = |h: &FakeHost, name: &str| h.item_key(&Identifier::parse(name).unwrap()).unwrap();
    let dirt = ItemStack::new(key(&host, "minecraft:dirt"), 1).unwrap();
    let sapling = ItemStack::new(key(&host, "minecraft:oak_sapling"), 1).unwrap();

    let level = host.level.level();
    let pot_pos = [0, 64, 0];
    let chest_pos = [0, 63, 0];
    host.level.set_block(pot_pos, "botanypots:terracotta_hopper_botany_pot");
    host.level.set_block(chest_pos, "minecraft:chest");
    host.level.block_entity(chest_pos).with_items(27);

    let mut pot_entity = ModBlockEntity::new("botanypots:terracotta_hopper_botany_pot".to_owned(), Default::default());
    pot_entity.items = vec![None; SLOT_COUNT];
    pot_entity.items[SOIL_SLOT] = Some(dirt);
    pot_entity.items[SEED_SLOT] = Some(sapling);

    let part = BotanyPotPart;
    let mut harvested = false;
    let mut export_pulses = 0;

    for _ in 0..1205 {
        let mut reply = BlockEntityTickReply::Unchanged;
        {
            let server: &mut dyn ServerHost = &mut host;
            let mut ev = BlockEntityTickEvent {
                pos: pot_pos,
                entity: ModBlockEntityView::new(&mut pot_entity),
                reply: &mut reply,
            };
            part.block_entity_tick(server, &mut ev);
        }
        if pot_entity.data.get(7).copied().unwrap_or(0) != 0 {
            export_pulses += 1;
        }
        if pot_entity.items[STORAGE_START].is_some() {
            harvested = true;
            break;
        }
    }

    assert!(harvested, "oak_sapling must grow and auto-harvest into slots 3..15");
    assert!(export_pulses >= 1, "hopper export flag must pulse periodically");
    assert_eq!(pot_entity.data.get(1).copied(), Some(1200));

    // Verify block_entity_update_tag includes soil, crop, growth, required, valid=1.
    let tag: Compound = {
        let mut ev = BlockEntityUpdateTagEvent {
            pos: pot_pos,
            level,
            entity: &pot_entity,
        };
        part.block_entity_update_tag(&mut ev).expect("update tag")
    };
    assert_eq!(tag.get(&"bp_soil".into()), Some(&Tag::String("minecraft:dirt".into())));
    assert_eq!(tag.get(&"bp_crop".into()), Some(&Tag::String("oak_sapling".into())));
    assert_eq!(tag.get(&"bp_valid".into()), Some(&Tag::Int(1)));

    // Copy harvested output slots into a FakeContainer matching ModContainer Down face (3..15)
    // and prove move_resources transfers every harvested stack into the chest below.
    let storage_slots: Vec<Option<ItemStack>> = pot_entity.items[STORAGE_START..SLOT_COUNT].to_vec();
    let total_items: u32 = storage_slots.iter().flatten().map(ItemStack::count).sum();
    assert!(total_items >= 5, "expected log + stick + sapling + apple + leaves, got {total_items}");

    host.level.block_entity(pot_pos).with_items(storage_slots.len());
    host.level.block_entity(pot_pos).items.as_mut().unwrap().slots = storage_slots;

    let server: &mut dyn ServerHost = &mut host;
    let from = level.capability(server, &ITEMS, pot_pos, Some(Direction::Down)).unwrap();
    let to = level.capability(server, &ITEMS, chest_pos, Some(Direction::Up)).unwrap();
    let moved = server
        .transaction(|host, tx| move_resources(host, &from, &to, |_: &ItemResource| true, 64, tx))
        .expect("move_resources succeeded");
    assert_eq!(moved, total_items);

    let chest = host.level.block_entity_at(chest_pos).unwrap().items.as_ref().unwrap();
    assert_eq!(chest.count("minecraft:oak_log"), 1);
    assert_eq!(chest.count("minecraft:stick"), 1);
    assert_eq!(chest.count("minecraft:oak_sapling"), 1);
    assert_eq!(chest.count("minecraft:apple"), 1);
    assert_eq!(chest.count("minecraft:oak_leaves"), 1);

    // Removing soil & sapling must emit empty strings in update_tag so client merge clears ghosts!
    pot_entity.items[SOIL_SLOT] = None;
    pot_entity.items[SEED_SLOT] = None;
    let mut reply = BlockEntityTickReply::Unchanged;
    {
        let server: &mut dyn ServerHost = &mut host;
        let mut ev = BlockEntityTickEvent {
            pos: pot_pos,
            entity: ModBlockEntityView::new(&mut pot_entity),
            reply: &mut reply,
        };
        part.block_entity_tick(server, &mut ev);
    }
    let cleared_tag = {
        let mut ev = BlockEntityUpdateTagEvent {
            pos: pot_pos,
            level,
            entity: &pot_entity,
        };
        part.block_entity_update_tag(&mut ev).expect("cleared tag")
    };
    assert_eq!(cleared_tag.get(&"bp_soil".into()), Some(&Tag::String("".into())));
    assert_eq!(cleared_tag.get(&"bp_crop".into()), Some(&Tag::String("".into())));
    assert_eq!(cleared_tag.get(&"bp_valid".into()), Some(&Tag::Int(0)));
}

#[test]
fn all_ten_sky_orchards_saplings_lookup_display_and_drops() {
    use crate::catalog::{
        SKY_ORCHARD_TIERS, crop_block_display_id_from_seed, sky_orchards_bonus_drops,
    };
    use crate::rules::crop_block_display;

    assert_eq!(SKY_ORCHARD_TIERS.len(), 10);
    let mut prev_ticks = 0;
    for entry in SKY_ORCHARD_TIERS {
        let seed = format!("sky_orchards:{}_sapling", entry.tier);
        let acorn = format!("sky_orchards:{}_acorn", entry.tier);
        let resin = format!("sky_orchards:{}_resin", entry.tier);

        let crop = find_crop_by_seed(&seed).unwrap_or_else(|| panic!("missing {seed}"));
        assert_eq!(crop.id, seed);
        assert_eq!(crop.primary_drop, acorn);
        assert_eq!(crop.grow_time, entry.grow_time);
        assert!(
            crop.grow_time >= 240 && crop.grow_time <= 480,
            "{seed} grow_time out of 240..=480: {}",
            crop.grow_time
        );
        assert!(crop.grow_time > prev_ticks, "{seed} should scale upward");
        prev_ticks = crop.grow_time;

        assert!(crop_accepts_soil(crop, "minecraft:dirt"));
        assert!(crop_accepts_soil(crop, "minecraft:grass_block"));
        assert!(crop_accepts_soil(crop, "minecraft:coarse_dirt"));
        assert!(crop_accepts_soil(crop, "minecraft:podzol"));
        assert!(!crop_accepts_soil(crop, "minecraft:sand"));

        // Namespaced 3D display must NOT prepend `minecraft:`!
        assert_eq!(crop_block_display_id_from_seed(&seed), seed);
        assert_eq!(crop_block_display(&seed), (seed.clone(), None));

        let bonus = sky_orchards_bonus_drops(crop.id).expect("bonus drops");
        assert!(bonus.iter().any(|d| d.item_id == acorn && d.count == 1 && (d.chance - 0.75).abs() < 1e-6));
        assert!(bonus.iter().any(|d| d.item_id == resin && d.count == 1 && (d.chance - 0.50).abs() < 1e-6));
        assert!(bonus.iter().any(|d| d.item_id == seed && d.count == 1 && (d.chance - 0.10).abs() < 1e-6));
        assert!(bonus.iter().any(|d| d.item_id == "minecraft:stick" && d.count == 1 && (d.chance - 0.50).abs() < 1e-6));
    }

    assert!(sky_orchards_bonus_drops("oak_sapling").is_none());
    assert!(sky_orchards_bonus_drops("sky_orchards:unknown_sapling").is_none());
}

#[test]
fn custom_crops_config_parsing_validation_and_resolution() {
    use crate::catalog::{CropMatch, resolve_crop_by_seed};
    use crate::config::parse_drop_spec;
    use crate::rules::crop_block_display;

    // Drop spec syntax variants + invalid inputs
    let d1 = parse_drop_spec("mymod:berry").expect("bare item");
    assert_eq!(d1.item_id, "mymod:berry");
    assert_eq!(d1.count, 1);
    assert!((d1.chance - 1.0).abs() < 1e-6);

    let d2 = parse_drop_spec("mymod:berry:3").expect("item:count");
    assert_eq!(d2.count, 3);
    assert!((d2.chance - 1.0).abs() < 1e-6);

    let d3 = parse_drop_spec("mymod:berry:2:0.25").expect("item:count:chance");
    assert_eq!(d3.count, 2);
    assert!((d3.chance - 0.25).abs() < 1e-6);

    assert!(parse_drop_spec("no_namespace").is_none());
    assert!(parse_drop_spec("bad:item:abc").is_none());
    assert!(parse_drop_spec("bad:item:1:2:3").is_none());

    let toml = r#"
global_growth_modifier = 1.5

[[custom_crops]]
seed = "mymod:mystic_sapling"
soil_categories = ["dirt", "sand"]
growth_ticks = 300
drops = ["mymod:mystic_acorn:2:1.0", "mymod:mystic_resin:1:0.5"]
display_block = "mymod:mystic_bush"

# Invalid entry: missing namespace in seed -> skipped
[[custom_crops]]
seed = "invalid_seed"
soil_categories = ["dirt"]

# Invalid entry: unknown soil category only -> skipped
[[custom_crops]]
seed = "mymod:orphan_crop"
soil_categories = ["nonexistent_soil_cat"]

# Minimal entry: defaults soil to SAPLING_SOILS, drops to seed, growth_ticks clamped
[[custom_crops]]
seed = "mymod:tiny_crop"
growth_ticks = 5

# Override existing built-in crop via config
[[custom_crops]]
seed = "sky_orchards:dirt_sapling"
soil_categories = ["dirt"]
growth_ticks = 100
drops = ["minecraft:dirt:4:1.0"]
"#;

    let cfg = GameplayConfig::parse(toml);
    assert!((cfg.global_growth_modifier - 1.5).abs() < 1e-6);
    assert_eq!(cfg.custom_crops.len(), 3);

    let mystic = resolve_crop_by_seed("mymod:mystic_sapling", &cfg.custom_crops).expect("mystic");
    assert!(matches!(mystic, CropMatch::Custom(_)));
    assert_eq!(mystic.grow_time(), 300);
    assert!(mystic.accepts_soil("minecraft:dirt"));
    assert!(mystic.accepts_soil("minecraft:sand"));
    assert!(!mystic.accepts_soil("minecraft:soul_sand"));
    assert_eq!(mystic.display_block(), "mymod:mystic_bush");
    assert_eq!(crop_block_display(mystic.display_block()), ("mymod:mystic_bush".to_owned(), None));

    let tiny = resolve_crop_by_seed("mymod:tiny_crop", &cfg.custom_crops).expect("tiny");
    assert_eq!(tiny.grow_time(), 20); // clamped floor
    assert!(tiny.accepts_soil("minecraft:dirt"));
    assert_eq!(tiny.display_block(), "mymod:tiny_crop");

    // Config override wins over built-in catalog
    let overridden = resolve_crop_by_seed("sky_orchards:dirt_sapling", &cfg.custom_crops).expect("override");
    assert!(matches!(overridden, CropMatch::Custom(_)));
    assert_eq!(overridden.grow_time(), 100);
}

#[test]
fn fake_host_sky_orchards_soft_fallback_without_sky_orchards_items() {
    use mod_api::prelude::ItemsHost;
    use mod_api::testing::FakeHost;
    use mod_api::{
        BlockEntityPart, BlockEntityTickEvent, BlockEntityTickReply, BlockEntityUpdateTagEvent,
        Compound, Identifier, ItemStack, ModBlockEntity, ModBlockEntityView, ServerHost, Tag,
    };

    use crate::pot::{BotanyPotPart, apply_config_text};
    use crate::rules::{SEED_SLOT, SLOT_COUNT, SOIL_SLOT};

    // Ensure default config is active.
    apply_config_text(DEFAULT_CONFIG_TOML);

    let mut host = FakeHost::new();
    // Register dirt, stick, and ONLY the sapling seed — intentionally omit sky_orchards:*_acorn/resin
    // to verify soft item lookup never panics when Sky Orchards items are absent.
    let ids = [
        Identifier::parse("minecraft:dirt").unwrap(),
        Identifier::parse("minecraft:stick").unwrap(),
        Identifier::parse("sky_orchards:dirt_sapling").unwrap(),
    ];
    host.registries.resolve_items(ids).unwrap();

    let key = |h: &FakeHost, name: &str| h.item_key(&Identifier::parse(name).unwrap()).unwrap();
    let dirt = ItemStack::new(key(&host, "minecraft:dirt"), 1).unwrap();
    let sapling = ItemStack::new(key(&host, "sky_orchards:dirt_sapling"), 1).unwrap();

    let level = host.level.level();
    let pot_pos = [1, 64, 1];
    host.level.set_block(pot_pos, "botanypots:terracotta_hopper_botany_pot");

    let mut pot_entity = ModBlockEntity::new(
        "botanypots:terracotta_hopper_botany_pot".to_owned(),
        Default::default(),
    );
    pot_entity.items = vec![None; SLOT_COUNT];
    pot_entity.items[SOIL_SLOT] = Some(dirt);
    pot_entity.items[SEED_SLOT] = Some(sapling);

    let part = BotanyPotPart;
    for _ in 0..245 {
        let mut reply = BlockEntityTickReply::Unchanged;
        let server: &mut dyn ServerHost = &mut host;
        let mut ev = BlockEntityTickEvent {
            pos: pot_pos,
            entity: ModBlockEntityView::new(&mut pot_entity),
            reply: &mut reply,
        };
        part.block_entity_tick(server, &mut ev);
    }

    assert_eq!(pot_entity.data.get(1).copied(), Some(240));
    let tag: Compound = {
        let mut ev = BlockEntityUpdateTagEvent {
            pos: pot_pos,
            level,
            entity: &pot_entity,
        };
        part.block_entity_update_tag(&mut ev).expect("update tag")
    };
    assert_eq!(
        tag.get(&"bp_crop".into()),
        Some(&Tag::String("sky_orchards:dirt_sapling".into()))
    );
    assert_eq!(tag.get(&"bp_valid".into()), Some(&Tag::Int(1)));
}
