//! Generated straight from Botany Pots 21.1.44 (LGPL-2.1-only) data JSONs.
//!
//! Covers all 183 pot block IDs, all 51 vanilla soils, all 73 vanilla crops plus
//! all 9 vanilla saplings/propagules (built-in Botany Trees support for Skyblock),
//! all 10 Sky Orchards resource saplings (`sky_orchards:<tier>_sapling`),
//! and all 6 vanilla pot interactions.

/// All 183 Botany Pot block IDs (61 materials × basic, hopper, waxed).
pub const POT_BLOCK_PATHS: [&str; 183] = [
    "black_concrete_botany_pot",
    "black_concrete_hopper_botany_pot",
    "black_concrete_waxed_botany_pot",
    "black_glazed_terracotta_botany_pot",
    "black_glazed_terracotta_hopper_botany_pot",
    "black_glazed_terracotta_waxed_botany_pot",
    "black_terracotta_botany_pot",
    "black_terracotta_hopper_botany_pot",
    "black_terracotta_waxed_botany_pot",
    "blue_concrete_botany_pot",
    "blue_concrete_hopper_botany_pot",
    "blue_concrete_waxed_botany_pot",
    "blue_glazed_terracotta_botany_pot",
    "blue_glazed_terracotta_hopper_botany_pot",
    "blue_glazed_terracotta_waxed_botany_pot",
    "blue_terracotta_botany_pot",
    "blue_terracotta_hopper_botany_pot",
    "blue_terracotta_waxed_botany_pot",
    "bricks_botany_pot",
    "bricks_hopper_botany_pot",
    "bricks_waxed_botany_pot",
    "brown_concrete_botany_pot",
    "brown_concrete_hopper_botany_pot",
    "brown_concrete_waxed_botany_pot",
    "brown_glazed_terracotta_botany_pot",
    "brown_glazed_terracotta_hopper_botany_pot",
    "brown_glazed_terracotta_waxed_botany_pot",
    "brown_terracotta_botany_pot",
    "brown_terracotta_hopper_botany_pot",
    "brown_terracotta_waxed_botany_pot",
    "cyan_concrete_botany_pot",
    "cyan_concrete_hopper_botany_pot",
    "cyan_concrete_waxed_botany_pot",
    "cyan_glazed_terracotta_botany_pot",
    "cyan_glazed_terracotta_hopper_botany_pot",
    "cyan_glazed_terracotta_waxed_botany_pot",
    "cyan_terracotta_botany_pot",
    "cyan_terracotta_hopper_botany_pot",
    "cyan_terracotta_waxed_botany_pot",
    "deepslate_bricks_botany_pot",
    "deepslate_bricks_hopper_botany_pot",
    "deepslate_bricks_waxed_botany_pot",
    "end_stone_bricks_botany_pot",
    "end_stone_bricks_hopper_botany_pot",
    "end_stone_bricks_waxed_botany_pot",
    "gray_concrete_botany_pot",
    "gray_concrete_hopper_botany_pot",
    "gray_concrete_waxed_botany_pot",
    "gray_glazed_terracotta_botany_pot",
    "gray_glazed_terracotta_hopper_botany_pot",
    "gray_glazed_terracotta_waxed_botany_pot",
    "gray_terracotta_botany_pot",
    "gray_terracotta_hopper_botany_pot",
    "gray_terracotta_waxed_botany_pot",
    "green_concrete_botany_pot",
    "green_concrete_hopper_botany_pot",
    "green_concrete_waxed_botany_pot",
    "green_glazed_terracotta_botany_pot",
    "green_glazed_terracotta_hopper_botany_pot",
    "green_glazed_terracotta_waxed_botany_pot",
    "green_terracotta_botany_pot",
    "green_terracotta_hopper_botany_pot",
    "green_terracotta_waxed_botany_pot",
    "light_blue_concrete_botany_pot",
    "light_blue_concrete_hopper_botany_pot",
    "light_blue_concrete_waxed_botany_pot",
    "light_blue_glazed_terracotta_botany_pot",
    "light_blue_glazed_terracotta_hopper_botany_pot",
    "light_blue_glazed_terracotta_waxed_botany_pot",
    "light_blue_terracotta_botany_pot",
    "light_blue_terracotta_hopper_botany_pot",
    "light_blue_terracotta_waxed_botany_pot",
    "light_gray_concrete_botany_pot",
    "light_gray_concrete_hopper_botany_pot",
    "light_gray_concrete_waxed_botany_pot",
    "light_gray_glazed_terracotta_botany_pot",
    "light_gray_glazed_terracotta_hopper_botany_pot",
    "light_gray_glazed_terracotta_waxed_botany_pot",
    "light_gray_terracotta_botany_pot",
    "light_gray_terracotta_hopper_botany_pot",
    "light_gray_terracotta_waxed_botany_pot",
    "lime_concrete_botany_pot",
    "lime_concrete_hopper_botany_pot",
    "lime_concrete_waxed_botany_pot",
    "lime_glazed_terracotta_botany_pot",
    "lime_glazed_terracotta_hopper_botany_pot",
    "lime_glazed_terracotta_waxed_botany_pot",
    "lime_terracotta_botany_pot",
    "lime_terracotta_hopper_botany_pot",
    "lime_terracotta_waxed_botany_pot",
    "magenta_concrete_botany_pot",
    "magenta_concrete_hopper_botany_pot",
    "magenta_concrete_waxed_botany_pot",
    "magenta_glazed_terracotta_botany_pot",
    "magenta_glazed_terracotta_hopper_botany_pot",
    "magenta_glazed_terracotta_waxed_botany_pot",
    "magenta_terracotta_botany_pot",
    "magenta_terracotta_hopper_botany_pot",
    "magenta_terracotta_waxed_botany_pot",
    "mossy_stone_bricks_botany_pot",
    "mossy_stone_bricks_hopper_botany_pot",
    "mossy_stone_bricks_waxed_botany_pot",
    "mud_bricks_botany_pot",
    "mud_bricks_hopper_botany_pot",
    "mud_bricks_waxed_botany_pot",
    "nether_bricks_botany_pot",
    "nether_bricks_hopper_botany_pot",
    "nether_bricks_waxed_botany_pot",
    "orange_concrete_botany_pot",
    "orange_concrete_hopper_botany_pot",
    "orange_concrete_waxed_botany_pot",
    "orange_glazed_terracotta_botany_pot",
    "orange_glazed_terracotta_hopper_botany_pot",
    "orange_glazed_terracotta_waxed_botany_pot",
    "orange_terracotta_botany_pot",
    "orange_terracotta_hopper_botany_pot",
    "orange_terracotta_waxed_botany_pot",
    "pink_concrete_botany_pot",
    "pink_concrete_hopper_botany_pot",
    "pink_concrete_waxed_botany_pot",
    "pink_glazed_terracotta_botany_pot",
    "pink_glazed_terracotta_hopper_botany_pot",
    "pink_glazed_terracotta_waxed_botany_pot",
    "pink_terracotta_botany_pot",
    "pink_terracotta_hopper_botany_pot",
    "pink_terracotta_waxed_botany_pot",
    "polished_blackstone_bricks_botany_pot",
    "polished_blackstone_bricks_hopper_botany_pot",
    "polished_blackstone_bricks_waxed_botany_pot",
    "prismarine_bricks_botany_pot",
    "prismarine_bricks_hopper_botany_pot",
    "prismarine_bricks_waxed_botany_pot",
    "purple_concrete_botany_pot",
    "purple_concrete_hopper_botany_pot",
    "purple_concrete_waxed_botany_pot",
    "purple_glazed_terracotta_botany_pot",
    "purple_glazed_terracotta_hopper_botany_pot",
    "purple_glazed_terracotta_waxed_botany_pot",
    "purple_terracotta_botany_pot",
    "purple_terracotta_hopper_botany_pot",
    "purple_terracotta_waxed_botany_pot",
    "quartz_bricks_botany_pot",
    "quartz_bricks_hopper_botany_pot",
    "quartz_bricks_waxed_botany_pot",
    "red_concrete_botany_pot",
    "red_concrete_hopper_botany_pot",
    "red_concrete_waxed_botany_pot",
    "red_glazed_terracotta_botany_pot",
    "red_glazed_terracotta_hopper_botany_pot",
    "red_glazed_terracotta_waxed_botany_pot",
    "red_nether_bricks_botany_pot",
    "red_nether_bricks_hopper_botany_pot",
    "red_nether_bricks_waxed_botany_pot",
    "red_terracotta_botany_pot",
    "red_terracotta_hopper_botany_pot",
    "red_terracotta_waxed_botany_pot",
    "stone_bricks_botany_pot",
    "stone_bricks_hopper_botany_pot",
    "stone_bricks_waxed_botany_pot",
    "terracotta_botany_pot",
    "terracotta_hopper_botany_pot",
    "terracotta_waxed_botany_pot",
    "tuff_bricks_botany_pot",
    "tuff_bricks_hopper_botany_pot",
    "tuff_bricks_waxed_botany_pot",
    "white_concrete_botany_pot",
    "white_concrete_hopper_botany_pot",
    "white_concrete_waxed_botany_pot",
    "white_glazed_terracotta_botany_pot",
    "white_glazed_terracotta_hopper_botany_pot",
    "white_glazed_terracotta_waxed_botany_pot",
    "white_terracotta_botany_pot",
    "white_terracotta_hopper_botany_pot",
    "white_terracotta_waxed_botany_pot",
    "yellow_concrete_botany_pot",
    "yellow_concrete_hopper_botany_pot",
    "yellow_concrete_waxed_botany_pot",
    "yellow_glazed_terracotta_botany_pot",
    "yellow_glazed_terracotta_hopper_botany_pot",
    "yellow_glazed_terracotta_waxed_botany_pot",
    "yellow_terracotta_botany_pot",
    "yellow_terracotta_hopper_botany_pot",
    "yellow_terracotta_waxed_botany_pot",
];

/// Vanilla soil definition (`block_derived_soil` + `soil` recipes).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SoilDef {
    pub item_id: &'static str,
    pub growth_modifier: f32,
    pub yield_modifier: f32,
}

pub const SOILS: [SoilDef; 51] = [
    SoilDef { item_id: "minecraft:andesite", growth_modifier: 0.00, yield_modifier: 0.00 },
    SoilDef { item_id: "minecraft:axolotl_bucket", growth_modifier: 0.00, yield_modifier: 0.00 },
    SoilDef { item_id: "minecraft:coarse_dirt", growth_modifier: 0.00, yield_modifier: 0.00 },
    SoilDef { item_id: "minecraft:cod_bucket", growth_modifier: 0.00, yield_modifier: 0.00 },
    SoilDef { item_id: "minecraft:crimson_nylium", growth_modifier: 0.00, yield_modifier: 0.00 },
    SoilDef { item_id: "minecraft:deepslate", growth_modifier: 0.00, yield_modifier: 0.00 },
    SoilDef { item_id: "minecraft:diorite", growth_modifier: 0.00, yield_modifier: 0.00 },
    SoilDef { item_id: "minecraft:dirt", growth_modifier: 0.00, yield_modifier: 0.00 },
    SoilDef { item_id: "minecraft:dirt_path", growth_modifier: 0.00, yield_modifier: 0.00 },
    SoilDef { item_id: "minecraft:end_stone", growth_modifier: 0.00, yield_modifier: 0.00 },
    SoilDef { item_id: "minecraft:farmland", growth_modifier: 0.10, yield_modifier: 0.00 },
    SoilDef { item_id: "minecraft:granite", growth_modifier: 0.00, yield_modifier: 0.00 },
    SoilDef { item_id: "minecraft:grass_block", growth_modifier: 0.00, yield_modifier: 0.00 },
    SoilDef { item_id: "minecraft:infested_deepslate", growth_modifier: 0.00, yield_modifier: 0.00 },
    SoilDef { item_id: "minecraft:infested_stone", growth_modifier: 0.00, yield_modifier: 0.00 },
    SoilDef { item_id: "minecraft:jungle_log", growth_modifier: 0.00, yield_modifier: 0.00 },
    SoilDef { item_id: "minecraft:jungle_wood", growth_modifier: 0.00, yield_modifier: 0.00 },
    SoilDef { item_id: "minecraft:lava_bucket", growth_modifier: 0.00, yield_modifier: 0.00 },
    SoilDef { item_id: "minecraft:moss_block", growth_modifier: 0.00, yield_modifier: 0.00 },
    SoilDef { item_id: "minecraft:mud", growth_modifier: 0.00, yield_modifier: 0.00 },
    SoilDef { item_id: "minecraft:muddy_mangrove_roots", growth_modifier: 0.00, yield_modifier: 0.00 },
    SoilDef { item_id: "minecraft:mycelium", growth_modifier: 0.00, yield_modifier: 0.00 },
    SoilDef { item_id: "minecraft:netherrack", growth_modifier: 0.00, yield_modifier: 0.00 },
    SoilDef { item_id: "minecraft:obsidian", growth_modifier: 0.00, yield_modifier: 0.00 },
    SoilDef { item_id: "minecraft:podzol", growth_modifier: 0.00, yield_modifier: 0.00 },
    SoilDef { item_id: "minecraft:polished_andesite", growth_modifier: 0.00, yield_modifier: 0.00 },
    SoilDef { item_id: "minecraft:polished_deepslate", growth_modifier: 0.00, yield_modifier: 0.00 },
    SoilDef { item_id: "minecraft:polished_diorite", growth_modifier: 0.00, yield_modifier: 0.00 },
    SoilDef { item_id: "minecraft:polished_granite", growth_modifier: 0.00, yield_modifier: 0.00 },
    SoilDef { item_id: "minecraft:powder_snow_bucket", growth_modifier: 0.00, yield_modifier: 0.00 },
    SoilDef { item_id: "minecraft:pufferfish_bucket", growth_modifier: 0.00, yield_modifier: 0.00 },
    SoilDef { item_id: "minecraft:red_sand", growth_modifier: 0.00, yield_modifier: 0.00 },
    SoilDef { item_id: "minecraft:rooted_dirt", growth_modifier: 0.00, yield_modifier: 0.00 },
    SoilDef { item_id: "minecraft:salmon_bucket", growth_modifier: 0.00, yield_modifier: 0.00 },
    SoilDef { item_id: "minecraft:sand", growth_modifier: 0.00, yield_modifier: 0.00 },
    SoilDef { item_id: "minecraft:sculk", growth_modifier: 0.00, yield_modifier: 0.00 },
    SoilDef { item_id: "minecraft:sculk_catalyst", growth_modifier: 0.10, yield_modifier: 0.00 },
    SoilDef { item_id: "minecraft:snow", growth_modifier: 0.00, yield_modifier: 0.00 },
    SoilDef { item_id: "minecraft:snow_block", growth_modifier: 0.00, yield_modifier: 0.00 },
    SoilDef { item_id: "minecraft:snowball", growth_modifier: 0.00, yield_modifier: 0.00 },
    SoilDef { item_id: "minecraft:soul_sand", growth_modifier: 0.00, yield_modifier: 0.00 },
    SoilDef { item_id: "minecraft:soul_soil", growth_modifier: 0.00, yield_modifier: 0.00 },
    SoilDef { item_id: "minecraft:stone", growth_modifier: 0.00, yield_modifier: 0.00 },
    SoilDef { item_id: "minecraft:stripped_jungle_log", growth_modifier: 0.00, yield_modifier: 0.00 },
    SoilDef { item_id: "minecraft:stripped_jungle_wood", growth_modifier: 0.00, yield_modifier: 0.00 },
    SoilDef { item_id: "minecraft:suspicious_sand", growth_modifier: 0.00, yield_modifier: 0.00 },
    SoilDef { item_id: "minecraft:tadpole_bucket", growth_modifier: 0.00, yield_modifier: 0.00 },
    SoilDef { item_id: "minecraft:tropical_fish_bucket", growth_modifier: 0.00, yield_modifier: 0.00 },
    SoilDef { item_id: "minecraft:tuff", growth_modifier: 0.00, yield_modifier: 0.00 },
    SoilDef { item_id: "minecraft:warped_nylium", growth_modifier: 0.00, yield_modifier: 0.00 },
    SoilDef { item_id: "minecraft:water_bucket", growth_modifier: 0.00, yield_modifier: 0.00 },
];

/// Vanilla crop definition (`block_derived_crop` recipes).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CropDef {
    pub id: &'static str,
    pub seeds: &'static [&'static str],
    pub valid_soils: &'static [&'static str],
    pub grow_time: i32,
    pub primary_drop: &'static str,
}

/// Soil sets shared by vanilla and modded saplings/propagules (built-in Botany Trees support).
pub const SAPLING_SOILS: &[&str] = &[
    "minecraft:coarse_dirt",
    "minecraft:dirt",
    "minecraft:farmland",
    "minecraft:grass_block",
    "minecraft:moss_block",
    "minecraft:mud",
    "minecraft:muddy_mangrove_roots",
    "minecraft:mycelium",
    "minecraft:podzol",
    "minecraft:rooted_dirt",
];

/// A single probabilistic drop entry used by modded (Sky Orchards) and config-defined custom crops.
#[derive(Debug, Clone, PartialEq)]
pub struct CropDrop {
    pub item_id: String,
    pub count: u32,
    pub chance: f32,
}

/// Static Sky Orchards resource sapling tier specification (mirrors `horizon-sky-orchards`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SkyOrchardTier {
    pub tier: &'static str,
    pub grow_time: i32,
}

/// All 10 Sky Orchards tiers with SkyFactory 4-style growth progression (240..=480 ticks).
pub const SKY_ORCHARD_TIERS: [SkyOrchardTier; 10] = [
    SkyOrchardTier { tier: "dirt", grow_time: 240 },
    SkyOrchardTier { tier: "petrified", grow_time: 260 },
    SkyOrchardTier { tier: "clay", grow_time: 280 },
    SkyOrchardTier { tier: "gravel", grow_time: 300 },
    SkyOrchardTier { tier: "sand", grow_time: 320 },
    SkyOrchardTier { tier: "coal", grow_time: 360 },
    SkyOrchardTier { tier: "copper", grow_time: 380 },
    SkyOrchardTier { tier: "iron", grow_time: 420 },
    SkyOrchardTier { tier: "gold", grow_time: 450 },
    SkyOrchardTier { tier: "diamond", grow_time: 480 },
];

pub const CROPS: [CropDef; 92] = [
    CropDef { id: "allium", seeds: &["minecraft:allium"], valid_soils: &["minecraft:coarse_dirt", "minecraft:dirt", "minecraft:farmland", "minecraft:grass_block", "minecraft:moss_block", "minecraft:mud", "minecraft:muddy_mangrove_roots", "minecraft:mycelium", "minecraft:podzol", "minecraft:rooted_dirt"], grow_time: 1200, primary_drop: "minecraft:allium" },
    CropDef { id: "azalea", seeds: &["minecraft:azalea"], valid_soils: &["minecraft:coarse_dirt", "minecraft:dirt", "minecraft:farmland", "minecraft:grass_block", "minecraft:moss_block", "minecraft:mud", "minecraft:muddy_mangrove_roots", "minecraft:mycelium", "minecraft:podzol", "minecraft:rooted_dirt"], grow_time: 1200, primary_drop: "minecraft:azalea" },
    CropDef { id: "azure_bluet", seeds: &["minecraft:azure_bluet"], valid_soils: &["minecraft:coarse_dirt", "minecraft:dirt", "minecraft:farmland", "minecraft:grass_block", "minecraft:moss_block", "minecraft:mud", "minecraft:muddy_mangrove_roots", "minecraft:mycelium", "minecraft:podzol", "minecraft:rooted_dirt"], grow_time: 1200, primary_drop: "minecraft:azure_bluet" },
    CropDef { id: "bamboo", seeds: &["minecraft:bamboo"], valid_soils: &["minecraft:coarse_dirt", "minecraft:dirt", "minecraft:farmland", "minecraft:grass_block", "minecraft:moss_block", "minecraft:mud", "minecraft:muddy_mangrove_roots", "minecraft:mycelium", "minecraft:podzol", "minecraft:rooted_dirt"], grow_time: 1200, primary_drop: "minecraft:bamboo" },
    CropDef { id: "beetroots", seeds: &["minecraft:beetroot_seeds"], valid_soils: &["minecraft:coarse_dirt", "minecraft:dirt", "minecraft:farmland", "minecraft:grass_block", "minecraft:moss_block", "minecraft:mud", "minecraft:muddy_mangrove_roots", "minecraft:mycelium", "minecraft:podzol", "minecraft:rooted_dirt"], grow_time: 1200, primary_drop: "minecraft:beetroot" },
    CropDef { id: "big_dripleaf", seeds: &["minecraft:big_dripleaf"], valid_soils: &["minecraft:coarse_dirt", "minecraft:dirt", "minecraft:farmland", "minecraft:grass_block", "minecraft:moss_block", "minecraft:mud", "minecraft:muddy_mangrove_roots", "minecraft:mycelium", "minecraft:podzol", "minecraft:rooted_dirt"], grow_time: 1200, primary_drop: "minecraft:big_dripleaf" },
    CropDef { id: "blue_orchid", seeds: &["minecraft:blue_orchid"], valid_soils: &["minecraft:coarse_dirt", "minecraft:dirt", "minecraft:farmland", "minecraft:grass_block", "minecraft:moss_block", "minecraft:mud", "minecraft:muddy_mangrove_roots", "minecraft:mycelium", "minecraft:podzol", "minecraft:rooted_dirt"], grow_time: 1200, primary_drop: "minecraft:blue_orchid" },
    CropDef { id: "brain_coral", seeds: &["minecraft:brain_coral"], valid_soils: &["minecraft:axolotl_bucket", "minecraft:cod_bucket", "minecraft:pufferfish_bucket", "minecraft:salmon_bucket", "minecraft:tadpole_bucket", "minecraft:tropical_fish_bucket", "minecraft:water_bucket"], grow_time: 1200, primary_drop: "minecraft:brain_coral" },
    CropDef { id: "brain_coral_fan", seeds: &["minecraft:brain_coral_fan"], valid_soils: &["minecraft:axolotl_bucket", "minecraft:cod_bucket", "minecraft:pufferfish_bucket", "minecraft:salmon_bucket", "minecraft:tadpole_bucket", "minecraft:tropical_fish_bucket", "minecraft:water_bucket"], grow_time: 1200, primary_drop: "minecraft:brain_coral_fan" },
    CropDef { id: "brown_mushroom", seeds: &["minecraft:brown_mushroom"], valid_soils: &["minecraft:crimson_nylium", "minecraft:mycelium", "minecraft:netherrack", "minecraft:podzol", "minecraft:warped_nylium"], grow_time: 1200, primary_drop: "minecraft:brown_mushroom" },
    CropDef { id: "bubble_coral", seeds: &["minecraft:bubble_coral"], valid_soils: &["minecraft:axolotl_bucket", "minecraft:cod_bucket", "minecraft:pufferfish_bucket", "minecraft:salmon_bucket", "minecraft:tadpole_bucket", "minecraft:tropical_fish_bucket", "minecraft:water_bucket"], grow_time: 1200, primary_drop: "minecraft:bubble_coral" },
    CropDef { id: "bubble_coral_fan", seeds: &["minecraft:bubble_coral_fan"], valid_soils: &["minecraft:axolotl_bucket", "minecraft:cod_bucket", "minecraft:pufferfish_bucket", "minecraft:salmon_bucket", "minecraft:tadpole_bucket", "minecraft:tropical_fish_bucket", "minecraft:water_bucket"], grow_time: 1200, primary_drop: "minecraft:bubble_coral_fan" },
    CropDef { id: "cactus", seeds: &["minecraft:cactus"], valid_soils: &["minecraft:red_sand", "minecraft:sand"], grow_time: 1200, primary_drop: "minecraft:cactus" },
    CropDef { id: "carrots", seeds: &["minecraft:carrot"], valid_soils: &["minecraft:coarse_dirt", "minecraft:dirt", "minecraft:farmland", "minecraft:grass_block", "minecraft:moss_block", "minecraft:mud", "minecraft:muddy_mangrove_roots", "minecraft:mycelium", "minecraft:podzol", "minecraft:rooted_dirt"], grow_time: 1200, primary_drop: "minecraft:carrot" },
    CropDef { id: "cave_vines", seeds: &["minecraft:glow_berries"], valid_soils: &["minecraft:coarse_dirt", "minecraft:dirt", "minecraft:farmland", "minecraft:grass_block", "minecraft:moss_block", "minecraft:mud", "minecraft:muddy_mangrove_roots", "minecraft:mycelium", "minecraft:podzol", "minecraft:rooted_dirt"], grow_time: 1200, primary_drop: "minecraft:glow_berries" },
    CropDef { id: "chorus_flower", seeds: &["minecraft:chorus_flower"], valid_soils: &["minecraft:end_stone"], grow_time: 1200, primary_drop: "minecraft:chorus_flower" },
    CropDef { id: "cocoa", seeds: &["minecraft:cocoa_beans"], valid_soils: &["minecraft:jungle_log", "minecraft:jungle_wood"], grow_time: 1200, primary_drop: "minecraft:cocoa_beans" },
    CropDef { id: "cornflower", seeds: &["minecraft:cornflower"], valid_soils: &["minecraft:coarse_dirt", "minecraft:dirt", "minecraft:farmland", "minecraft:grass_block", "minecraft:moss_block", "minecraft:mud", "minecraft:muddy_mangrove_roots", "minecraft:mycelium", "minecraft:podzol", "minecraft:rooted_dirt"], grow_time: 1200, primary_drop: "minecraft:cornflower" },
    CropDef { id: "crimson_fungus", seeds: &["minecraft:crimson_fungus"], valid_soils: &["minecraft:crimson_nylium", "minecraft:dirt", "minecraft:farmland", "minecraft:mycelium", "minecraft:netherrack", "minecraft:soul_soil", "minecraft:warped_nylium"], grow_time: 1200, primary_drop: "minecraft:crimson_fungus" },
    CropDef { id: "crimson_roots", seeds: &["minecraft:crimson_roots"], valid_soils: &["minecraft:crimson_nylium", "minecraft:dirt", "minecraft:farmland", "minecraft:mycelium", "minecraft:netherrack", "minecraft:soul_soil", "minecraft:warped_nylium"], grow_time: 1200, primary_drop: "minecraft:crimson_roots" },
    CropDef { id: "dandelion", seeds: &["minecraft:dandelion"], valid_soils: &["minecraft:coarse_dirt", "minecraft:dirt", "minecraft:farmland", "minecraft:grass_block", "minecraft:moss_block", "minecraft:mud", "minecraft:muddy_mangrove_roots", "minecraft:mycelium", "minecraft:podzol", "minecraft:rooted_dirt"], grow_time: 1200, primary_drop: "minecraft:dandelion" },
    CropDef { id: "fern", seeds: &["minecraft:fern"], valid_soils: &["minecraft:coarse_dirt", "minecraft:dirt", "minecraft:farmland", "minecraft:grass_block", "minecraft:moss_block", "minecraft:mud", "minecraft:muddy_mangrove_roots", "minecraft:mycelium", "minecraft:podzol", "minecraft:rooted_dirt"], grow_time: 1200, primary_drop: "minecraft:fern" },
    CropDef { id: "fire_coral", seeds: &["minecraft:fire_coral"], valid_soils: &["minecraft:axolotl_bucket", "minecraft:cod_bucket", "minecraft:pufferfish_bucket", "minecraft:salmon_bucket", "minecraft:tadpole_bucket", "minecraft:tropical_fish_bucket", "minecraft:water_bucket"], grow_time: 1200, primary_drop: "minecraft:fire_coral" },
    CropDef { id: "fire_coral_fan", seeds: &["minecraft:fire_coral_fan"], valid_soils: &["minecraft:axolotl_bucket", "minecraft:cod_bucket", "minecraft:pufferfish_bucket", "minecraft:salmon_bucket", "minecraft:tadpole_bucket", "minecraft:tropical_fish_bucket", "minecraft:water_bucket"], grow_time: 1200, primary_drop: "minecraft:fire_coral_fan" },
    CropDef { id: "flowering_azalea", seeds: &["minecraft:flowering_azalea"], valid_soils: &["minecraft:coarse_dirt", "minecraft:dirt", "minecraft:farmland", "minecraft:grass_block", "minecraft:moss_block", "minecraft:mud", "minecraft:muddy_mangrove_roots", "minecraft:mycelium", "minecraft:podzol", "minecraft:rooted_dirt"], grow_time: 1200, primary_drop: "minecraft:flowering_azalea" },
    CropDef { id: "glow_lichen", seeds: &["minecraft:glow_lichen"], valid_soils: &["minecraft:andesite", "minecraft:coarse_dirt", "minecraft:deepslate", "minecraft:diorite", "minecraft:dirt", "minecraft:granite", "minecraft:grass_block", "minecraft:moss_block", "minecraft:mud", "minecraft:muddy_mangrove_roots", "minecraft:mycelium", "minecraft:podzol", "minecraft:rooted_dirt", "minecraft:stone"], grow_time: 1200, primary_drop: "minecraft:glow_lichen" },
    CropDef { id: "horn_coral", seeds: &["minecraft:horn_coral"], valid_soils: &["minecraft:axolotl_bucket", "minecraft:cod_bucket", "minecraft:pufferfish_bucket", "minecraft:salmon_bucket", "minecraft:tadpole_bucket", "minecraft:tropical_fish_bucket", "minecraft:water_bucket"], grow_time: 1200, primary_drop: "minecraft:horn_coral" },
    CropDef { id: "horn_coral_fan", seeds: &["minecraft:horn_coral_fan"], valid_soils: &["minecraft:axolotl_bucket", "minecraft:cod_bucket", "minecraft:pufferfish_bucket", "minecraft:salmon_bucket", "minecraft:tadpole_bucket", "minecraft:tropical_fish_bucket", "minecraft:water_bucket"], grow_time: 1200, primary_drop: "minecraft:horn_coral_fan" },
    CropDef { id: "kelp", seeds: &["minecraft:kelp"], valid_soils: &["minecraft:axolotl_bucket", "minecraft:cod_bucket", "minecraft:pufferfish_bucket", "minecraft:salmon_bucket", "minecraft:tadpole_bucket", "minecraft:tropical_fish_bucket", "minecraft:water_bucket"], grow_time: 1200, primary_drop: "minecraft:kelp" },
    CropDef { id: "large_fern", seeds: &["minecraft:large_fern"], valid_soils: &["minecraft:coarse_dirt", "minecraft:dirt", "minecraft:farmland", "minecraft:grass_block", "minecraft:moss_block", "minecraft:mud", "minecraft:muddy_mangrove_roots", "minecraft:mycelium", "minecraft:podzol", "minecraft:rooted_dirt"], grow_time: 1200, primary_drop: "minecraft:fern" },
    CropDef { id: "lilac", seeds: &["minecraft:lilac"], valid_soils: &["minecraft:coarse_dirt", "minecraft:dirt", "minecraft:farmland", "minecraft:grass_block", "minecraft:moss_block", "minecraft:mud", "minecraft:muddy_mangrove_roots", "minecraft:mycelium", "minecraft:podzol", "minecraft:rooted_dirt"], grow_time: 1200, primary_drop: "minecraft:lilac" },
    CropDef { id: "lily_of_the_valley", seeds: &["minecraft:lily_of_the_valley"], valid_soils: &["minecraft:coarse_dirt", "minecraft:dirt", "minecraft:farmland", "minecraft:grass_block", "minecraft:moss_block", "minecraft:mud", "minecraft:muddy_mangrove_roots", "minecraft:mycelium", "minecraft:podzol", "minecraft:rooted_dirt"], grow_time: 1200, primary_drop: "minecraft:lily_of_the_valley" },
    CropDef { id: "lily_pad", seeds: &["minecraft:lily_pad"], valid_soils: &["minecraft:axolotl_bucket", "minecraft:cod_bucket", "minecraft:pufferfish_bucket", "minecraft:salmon_bucket", "minecraft:tadpole_bucket", "minecraft:tropical_fish_bucket", "minecraft:water_bucket"], grow_time: 1200, primary_drop: "minecraft:lily_pad" },
    CropDef { id: "melon", seeds: &["minecraft:melon_seeds"], valid_soils: &["minecraft:coarse_dirt", "minecraft:dirt", "minecraft:farmland", "minecraft:grass_block", "minecraft:moss_block", "minecraft:mud", "minecraft:muddy_mangrove_roots", "minecraft:mycelium", "minecraft:podzol", "minecraft:rooted_dirt"], grow_time: 1200, primary_drop: "minecraft:melon_slice" },
    CropDef { id: "moss_block", seeds: &["minecraft:moss_block"], valid_soils: &["minecraft:andesite", "minecraft:coarse_dirt", "minecraft:deepslate", "minecraft:diorite", "minecraft:dirt", "minecraft:granite", "minecraft:grass_block", "minecraft:moss_block", "minecraft:mud", "minecraft:muddy_mangrove_roots", "minecraft:mycelium", "minecraft:podzol", "minecraft:rooted_dirt", "minecraft:stone"], grow_time: 1200, primary_drop: "minecraft:moss_block" },
    CropDef { id: "nether_sprouts", seeds: &["minecraft:nether_sprouts"], valid_soils: &["minecraft:crimson_nylium", "minecraft:dirt", "minecraft:farmland", "minecraft:mycelium", "minecraft:netherrack", "minecraft:soul_soil", "minecraft:warped_nylium"], grow_time: 1200, primary_drop: "minecraft:nether_sprouts" },
    CropDef { id: "nether_wart", seeds: &["minecraft:nether_wart"], valid_soils: &["minecraft:soul_sand", "minecraft:soul_soil"], grow_time: 1200, primary_drop: "minecraft:nether_wart" },
    CropDef { id: "orange_tulip", seeds: &["minecraft:orange_tulip"], valid_soils: &["minecraft:coarse_dirt", "minecraft:dirt", "minecraft:farmland", "minecraft:grass_block", "minecraft:moss_block", "minecraft:mud", "minecraft:muddy_mangrove_roots", "minecraft:mycelium", "minecraft:podzol", "minecraft:rooted_dirt"], grow_time: 1200, primary_drop: "minecraft:orange_tulip" },
    CropDef { id: "oxeye_daisy", seeds: &["minecraft:oxeye_daisy"], valid_soils: &["minecraft:coarse_dirt", "minecraft:dirt", "minecraft:farmland", "minecraft:grass_block", "minecraft:moss_block", "minecraft:mud", "minecraft:muddy_mangrove_roots", "minecraft:mycelium", "minecraft:podzol", "minecraft:rooted_dirt"], grow_time: 1200, primary_drop: "minecraft:oxeye_daisy" },
    CropDef { id: "peony", seeds: &["minecraft:peony"], valid_soils: &["minecraft:coarse_dirt", "minecraft:dirt", "minecraft:farmland", "minecraft:grass_block", "minecraft:moss_block", "minecraft:mud", "minecraft:muddy_mangrove_roots", "minecraft:mycelium", "minecraft:podzol", "minecraft:rooted_dirt"], grow_time: 1200, primary_drop: "minecraft:peony" },
    CropDef { id: "pink_petals", seeds: &["minecraft:pink_petals"], valid_soils: &["minecraft:coarse_dirt", "minecraft:dirt", "minecraft:farmland", "minecraft:grass_block", "minecraft:moss_block", "minecraft:mud", "minecraft:muddy_mangrove_roots", "minecraft:mycelium", "minecraft:podzol", "minecraft:rooted_dirt"], grow_time: 1200, primary_drop: "minecraft:pink_petals" },
    CropDef { id: "pink_tulip", seeds: &["minecraft:pink_tulip"], valid_soils: &["minecraft:coarse_dirt", "minecraft:dirt", "minecraft:farmland", "minecraft:grass_block", "minecraft:moss_block", "minecraft:mud", "minecraft:muddy_mangrove_roots", "minecraft:mycelium", "minecraft:podzol", "minecraft:rooted_dirt"], grow_time: 1200, primary_drop: "minecraft:pink_tulip" },
    CropDef { id: "pitcher_plant", seeds: &["minecraft:pitcher_plant", "minecraft:pitcher_pod"], valid_soils: &["minecraft:coarse_dirt", "minecraft:dirt", "minecraft:farmland", "minecraft:grass_block", "minecraft:moss_block", "minecraft:mud", "minecraft:muddy_mangrove_roots", "minecraft:mycelium", "minecraft:podzol", "minecraft:rooted_dirt"], grow_time: 1200, primary_drop: "minecraft:pitcher_plant" },
    CropDef { id: "poppy", seeds: &["minecraft:poppy"], valid_soils: &["minecraft:coarse_dirt", "minecraft:dirt", "minecraft:farmland", "minecraft:grass_block", "minecraft:moss_block", "minecraft:mud", "minecraft:muddy_mangrove_roots", "minecraft:mycelium", "minecraft:podzol", "minecraft:rooted_dirt"], grow_time: 1200, primary_drop: "minecraft:poppy" },
    CropDef { id: "potatoes", seeds: &["minecraft:potato"], valid_soils: &["minecraft:coarse_dirt", "minecraft:dirt", "minecraft:farmland", "minecraft:grass_block", "minecraft:moss_block", "minecraft:mud", "minecraft:muddy_mangrove_roots", "minecraft:mycelium", "minecraft:podzol", "minecraft:rooted_dirt"], grow_time: 1200, primary_drop: "minecraft:potato" },
    CropDef { id: "pumpkin", seeds: &["minecraft:pumpkin_seeds"], valid_soils: &["minecraft:coarse_dirt", "minecraft:dirt", "minecraft:farmland", "minecraft:grass_block", "minecraft:moss_block", "minecraft:mud", "minecraft:muddy_mangrove_roots", "minecraft:mycelium", "minecraft:podzol", "minecraft:rooted_dirt"], grow_time: 1200, primary_drop: "minecraft:pumpkin" },
    CropDef { id: "red_mushroom", seeds: &["minecraft:red_mushroom"], valid_soils: &["minecraft:crimson_nylium", "minecraft:mycelium", "minecraft:netherrack", "minecraft:podzol", "minecraft:warped_nylium"], grow_time: 1200, primary_drop: "minecraft:red_mushroom" },
    CropDef { id: "red_tulip", seeds: &["minecraft:red_tulip"], valid_soils: &["minecraft:coarse_dirt", "minecraft:dirt", "minecraft:farmland", "minecraft:grass_block", "minecraft:moss_block", "minecraft:mud", "minecraft:muddy_mangrove_roots", "minecraft:mycelium", "minecraft:podzol", "minecraft:rooted_dirt"], grow_time: 1200, primary_drop: "minecraft:red_tulip" },
    CropDef { id: "rose_bush", seeds: &["minecraft:rose_bush"], valid_soils: &["minecraft:coarse_dirt", "minecraft:dirt", "minecraft:farmland", "minecraft:grass_block", "minecraft:moss_block", "minecraft:mud", "minecraft:muddy_mangrove_roots", "minecraft:mycelium", "minecraft:podzol", "minecraft:rooted_dirt"], grow_time: 1200, primary_drop: "minecraft:rose_bush" },
    CropDef { id: "sculk", seeds: &["minecraft:sculk"], valid_soils: &["minecraft:sculk", "minecraft:sculk_catalyst"], grow_time: 2400, primary_drop: "minecraft:sculk" },
    CropDef { id: "sculk_catalyst", seeds: &["minecraft:sculk_catalyst"], valid_soils: &["minecraft:sculk", "minecraft:sculk_catalyst"], grow_time: 6000, primary_drop: "minecraft:sculk_catalyst" },
    CropDef { id: "sculk_sensor", seeds: &["minecraft:sculk_sensor"], valid_soils: &["minecraft:sculk", "minecraft:sculk_catalyst"], grow_time: 6000, primary_drop: "minecraft:sculk_sensor" },
    CropDef { id: "sculk_shrieker", seeds: &["minecraft:sculk_shrieker"], valid_soils: &["minecraft:sculk", "minecraft:sculk_catalyst"], grow_time: 6000, primary_drop: "minecraft:sculk_shrieker" },
    CropDef { id: "sculk_vein", seeds: &["minecraft:sculk_vein"], valid_soils: &["minecraft:sculk", "minecraft:sculk_catalyst"], grow_time: 1200, primary_drop: "minecraft:sculk_vein" },
    CropDef { id: "sea_pickle", seeds: &["minecraft:sea_pickle"], valid_soils: &["minecraft:axolotl_bucket", "minecraft:cod_bucket", "minecraft:pufferfish_bucket", "minecraft:salmon_bucket", "minecraft:tadpole_bucket", "minecraft:tropical_fish_bucket", "minecraft:water_bucket"], grow_time: 1200, primary_drop: "minecraft:sea_pickle" },
    CropDef { id: "seagrass", seeds: &["minecraft:seagrass"], valid_soils: &["minecraft:axolotl_bucket", "minecraft:cod_bucket", "minecraft:pufferfish_bucket", "minecraft:salmon_bucket", "minecraft:tadpole_bucket", "minecraft:tropical_fish_bucket", "minecraft:water_bucket"], grow_time: 1200, primary_drop: "minecraft:seagrass" },
    CropDef { id: "short_grass", seeds: &["minecraft:short_grass"], valid_soils: &["minecraft:coarse_dirt", "minecraft:dirt", "minecraft:farmland", "minecraft:grass_block", "minecraft:moss_block", "minecraft:mud", "minecraft:muddy_mangrove_roots", "minecraft:mycelium", "minecraft:podzol", "minecraft:rooted_dirt"], grow_time: 1200, primary_drop: "minecraft:short_grass" },
    CropDef { id: "small_dripleaf", seeds: &["minecraft:small_dripleaf"], valid_soils: &["minecraft:coarse_dirt", "minecraft:dirt", "minecraft:farmland", "minecraft:grass_block", "minecraft:moss_block", "minecraft:mud", "minecraft:muddy_mangrove_roots", "minecraft:mycelium", "minecraft:podzol", "minecraft:rooted_dirt"], grow_time: 1200, primary_drop: "minecraft:small_dripleaf" },
    CropDef { id: "spore_blossom", seeds: &["minecraft:spore_blossom"], valid_soils: &["minecraft:coarse_dirt", "minecraft:dirt", "minecraft:farmland", "minecraft:grass_block", "minecraft:moss_block", "minecraft:mud", "minecraft:muddy_mangrove_roots", "minecraft:mycelium", "minecraft:podzol", "minecraft:rooted_dirt"], grow_time: 1200, primary_drop: "minecraft:spore_blossom" },
    CropDef { id: "sugar_cane", seeds: &["minecraft:sugar_cane"], valid_soils: &["minecraft:coarse_dirt", "minecraft:dirt", "minecraft:farmland", "minecraft:grass_block", "minecraft:moss_block", "minecraft:mud", "minecraft:muddy_mangrove_roots", "minecraft:mycelium", "minecraft:podzol", "minecraft:red_sand", "minecraft:rooted_dirt", "minecraft:sand"], grow_time: 1200, primary_drop: "minecraft:sugar_cane" },
    CropDef { id: "sunflower", seeds: &["minecraft:sunflower"], valid_soils: &["minecraft:coarse_dirt", "minecraft:dirt", "minecraft:farmland", "minecraft:grass_block", "minecraft:moss_block", "minecraft:mud", "minecraft:muddy_mangrove_roots", "minecraft:mycelium", "minecraft:podzol", "minecraft:rooted_dirt"], grow_time: 1200, primary_drop: "minecraft:sunflower" },
    CropDef { id: "sweet_berry_bush", seeds: &["minecraft:sweet_berries"], valid_soils: &["minecraft:coarse_dirt", "minecraft:dirt", "minecraft:farmland", "minecraft:grass_block", "minecraft:moss_block", "minecraft:mud", "minecraft:muddy_mangrove_roots", "minecraft:mycelium", "minecraft:podzol", "minecraft:rooted_dirt"], grow_time: 1200, primary_drop: "minecraft:sweet_berries" },
    CropDef { id: "tall_grass", seeds: &["minecraft:tall_grass"], valid_soils: &["minecraft:coarse_dirt", "minecraft:dirt", "minecraft:farmland", "minecraft:grass_block", "minecraft:moss_block", "minecraft:mud", "minecraft:muddy_mangrove_roots", "minecraft:mycelium", "minecraft:podzol", "minecraft:rooted_dirt"], grow_time: 1200, primary_drop: "minecraft:short_grass" },
    CropDef { id: "torchflower", seeds: &["minecraft:torchflower_seeds", "minecraft:torchflower"], valid_soils: &["minecraft:coarse_dirt", "minecraft:dirt", "minecraft:farmland", "minecraft:grass_block", "minecraft:moss_block", "minecraft:mud", "minecraft:muddy_mangrove_roots", "minecraft:mycelium", "minecraft:podzol", "minecraft:rooted_dirt"], grow_time: 1200, primary_drop: "minecraft:torchflower" },
    CropDef { id: "tube_coral", seeds: &["minecraft:tube_coral"], valid_soils: &["minecraft:axolotl_bucket", "minecraft:cod_bucket", "minecraft:pufferfish_bucket", "minecraft:salmon_bucket", "minecraft:tadpole_bucket", "minecraft:tropical_fish_bucket", "minecraft:water_bucket"], grow_time: 1200, primary_drop: "minecraft:tube_coral" },
    CropDef { id: "tube_coral_fan", seeds: &["minecraft:tube_coral_fan"], valid_soils: &["minecraft:axolotl_bucket", "minecraft:cod_bucket", "minecraft:pufferfish_bucket", "minecraft:salmon_bucket", "minecraft:tadpole_bucket", "minecraft:tropical_fish_bucket", "minecraft:water_bucket"], grow_time: 1200, primary_drop: "minecraft:tube_coral_fan" },
    CropDef { id: "twisting_vines", seeds: &["minecraft:twisting_vines"], valid_soils: &["minecraft:crimson_nylium", "minecraft:dirt", "minecraft:farmland", "minecraft:mycelium", "minecraft:netherrack", "minecraft:soul_soil", "minecraft:warped_nylium"], grow_time: 1200, primary_drop: "minecraft:twisting_vines" },
    CropDef { id: "warped_fungus", seeds: &["minecraft:warped_fungus"], valid_soils: &["minecraft:crimson_nylium", "minecraft:dirt", "minecraft:farmland", "minecraft:mycelium", "minecraft:netherrack", "minecraft:soul_soil", "minecraft:warped_nylium"], grow_time: 1200, primary_drop: "minecraft:warped_fungus" },
    CropDef { id: "warped_roots", seeds: &["minecraft:warped_roots"], valid_soils: &["minecraft:crimson_nylium", "minecraft:dirt", "minecraft:farmland", "minecraft:mycelium", "minecraft:netherrack", "minecraft:soul_soil", "minecraft:warped_nylium"], grow_time: 1200, primary_drop: "minecraft:warped_roots" },
    CropDef { id: "weeping_vines", seeds: &["minecraft:weeping_vines"], valid_soils: &["minecraft:crimson_nylium", "minecraft:dirt", "minecraft:farmland", "minecraft:mycelium", "minecraft:netherrack", "minecraft:soul_soil", "minecraft:warped_nylium"], grow_time: 1200, primary_drop: "minecraft:weeping_vines" },
    CropDef { id: "wheat", seeds: &["minecraft:wheat_seeds"], valid_soils: &["minecraft:coarse_dirt", "minecraft:dirt", "minecraft:farmland", "minecraft:grass_block", "minecraft:moss_block", "minecraft:mud", "minecraft:muddy_mangrove_roots", "minecraft:mycelium", "minecraft:podzol", "minecraft:rooted_dirt"], grow_time: 1200, primary_drop: "minecraft:wheat" },
    CropDef { id: "white_tulip", seeds: &["minecraft:white_tulip"], valid_soils: &["minecraft:coarse_dirt", "minecraft:dirt", "minecraft:farmland", "minecraft:grass_block", "minecraft:moss_block", "minecraft:mud", "minecraft:muddy_mangrove_roots", "minecraft:mycelium", "minecraft:podzol", "minecraft:rooted_dirt"], grow_time: 1200, primary_drop: "minecraft:white_tulip" },
    CropDef { id: "wither_rose", seeds: &["minecraft:wither_rose"], valid_soils: &["minecraft:coarse_dirt", "minecraft:dirt", "minecraft:farmland", "minecraft:grass_block", "minecraft:moss_block", "minecraft:mud", "minecraft:muddy_mangrove_roots", "minecraft:mycelium", "minecraft:podzol", "minecraft:rooted_dirt", "minecraft:soul_sand", "minecraft:soul_soil"], grow_time: 1200, primary_drop: "minecraft:wither_rose" },
    // Built-in Botany Trees support (all 9 vanilla saplings/propagules for Skyblock loops).
    CropDef { id: "acacia_sapling", seeds: &["minecraft:acacia_sapling"], valid_soils: SAPLING_SOILS, grow_time: 1200, primary_drop: "minecraft:acacia_log" },
    CropDef { id: "birch_sapling", seeds: &["minecraft:birch_sapling"], valid_soils: SAPLING_SOILS, grow_time: 1200, primary_drop: "minecraft:birch_log" },
    CropDef { id: "cherry_sapling", seeds: &["minecraft:cherry_sapling"], valid_soils: SAPLING_SOILS, grow_time: 1200, primary_drop: "minecraft:cherry_log" },
    CropDef { id: "dark_oak_sapling", seeds: &["minecraft:dark_oak_sapling"], valid_soils: SAPLING_SOILS, grow_time: 1200, primary_drop: "minecraft:dark_oak_log" },
    CropDef { id: "jungle_sapling", seeds: &["minecraft:jungle_sapling"], valid_soils: SAPLING_SOILS, grow_time: 1200, primary_drop: "minecraft:jungle_log" },
    CropDef { id: "mangrove_propagule", seeds: &["minecraft:mangrove_propagule"], valid_soils: SAPLING_SOILS, grow_time: 1200, primary_drop: "minecraft:mangrove_log" },
    CropDef { id: "oak_sapling", seeds: &["minecraft:oak_sapling"], valid_soils: SAPLING_SOILS, grow_time: 1200, primary_drop: "minecraft:oak_log" },
    CropDef { id: "pale_oak_sapling", seeds: &["minecraft:pale_oak_sapling"], valid_soils: SAPLING_SOILS, grow_time: 1200, primary_drop: "minecraft:pale_oak_log" },
    CropDef { id: "spruce_sapling", seeds: &["minecraft:spruce_sapling"], valid_soils: SAPLING_SOILS, grow_time: 1200, primary_drop: "minecraft:spruce_log" },
    // Built-in Sky Orchards support (all 10 resource sapling tiers; soft item lookup).
    CropDef { id: "sky_orchards:dirt_sapling", seeds: &["sky_orchards:dirt_sapling"], valid_soils: SAPLING_SOILS, grow_time: 240, primary_drop: "sky_orchards:dirt_acorn" },
    CropDef { id: "sky_orchards:petrified_sapling", seeds: &["sky_orchards:petrified_sapling"], valid_soils: SAPLING_SOILS, grow_time: 260, primary_drop: "sky_orchards:petrified_acorn" },
    CropDef { id: "sky_orchards:clay_sapling", seeds: &["sky_orchards:clay_sapling"], valid_soils: SAPLING_SOILS, grow_time: 280, primary_drop: "sky_orchards:clay_acorn" },
    CropDef { id: "sky_orchards:gravel_sapling", seeds: &["sky_orchards:gravel_sapling"], valid_soils: SAPLING_SOILS, grow_time: 300, primary_drop: "sky_orchards:gravel_acorn" },
    CropDef { id: "sky_orchards:sand_sapling", seeds: &["sky_orchards:sand_sapling"], valid_soils: SAPLING_SOILS, grow_time: 320, primary_drop: "sky_orchards:sand_acorn" },
    CropDef { id: "sky_orchards:coal_sapling", seeds: &["sky_orchards:coal_sapling"], valid_soils: SAPLING_SOILS, grow_time: 360, primary_drop: "sky_orchards:coal_acorn" },
    CropDef { id: "sky_orchards:copper_sapling", seeds: &["sky_orchards:copper_sapling"], valid_soils: SAPLING_SOILS, grow_time: 380, primary_drop: "sky_orchards:copper_acorn" },
    CropDef { id: "sky_orchards:iron_sapling", seeds: &["sky_orchards:iron_sapling"], valid_soils: SAPLING_SOILS, grow_time: 420, primary_drop: "sky_orchards:iron_acorn" },
    CropDef { id: "sky_orchards:gold_sapling", seeds: &["sky_orchards:gold_sapling"], valid_soils: SAPLING_SOILS, grow_time: 450, primary_drop: "sky_orchards:gold_acorn" },
    CropDef { id: "sky_orchards:diamond_sapling", seeds: &["sky_orchards:diamond_sapling"], valid_soils: SAPLING_SOILS, grow_time: 480, primary_drop: "sky_orchards:diamond_acorn" },
];

/// Pot right-click transformation (`data/botanypots/recipe/minecraft/interaction/*.json`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PotInteractionDef {
    pub id: &'static str,
    pub held_is_shovel: bool,
    pub held_is_hoe: bool,
    pub held_item: Option<&'static str>,
    pub valid_soils: &'static [&'static str],
    pub new_soil: &'static str,
    pub extra_drop: Option<&'static str>,
}

pub const POT_INTERACTIONS: [PotInteractionDef; 6] = [
    PotInteractionDef { id: "flatten_dirt_path", held_is_shovel: true, held_is_hoe: false, held_item: None, valid_soils: &["minecraft:grass_block", "minecraft:dirt", "minecraft:podzol", "minecraft:coarse_dirt", "minecraft:mycelium", "minecraft:rooted_dirt"], new_soil: "minecraft:dirt_path", extra_drop: None },
    PotInteractionDef { id: "lava_to_obsidian", held_is_shovel: false, held_is_hoe: false, held_item: Some("minecraft:water_bucket"), valid_soils: &["minecraft:lava_bucket"], new_soil: "minecraft:obsidian", extra_drop: None },
    PotInteractionDef { id: "water_to_stone", held_is_shovel: false, held_is_hoe: false, held_item: Some("minecraft:lava_bucket"), valid_soils: &["minecraft:water_bucket"], new_soil: "minecraft:stone", extra_drop: None },
    PotInteractionDef { id: "till_coarse_dirt", held_is_shovel: false, held_is_hoe: true, held_item: None, valid_soils: &["minecraft:coarse_dirt"], new_soil: "minecraft:dirt", extra_drop: None },
    PotInteractionDef { id: "till_farmland", held_is_shovel: false, held_is_hoe: true, held_item: None, valid_soils: &["minecraft:dirt"], new_soil: "minecraft:farmland", extra_drop: None },
    PotInteractionDef { id: "till_rooted_dirt", held_is_shovel: false, held_is_hoe: true, held_item: None, valid_soils: &["minecraft:rooted_dirt"], new_soil: "minecraft:dirt", extra_drop: Some("minecraft:hanging_roots") },
];

pub fn find_soil(item_id: &str) -> Option<&'static SoilDef> {
    SOILS.iter().find(|s| s.item_id == item_id)
}

pub fn find_crop_by_seed(seed_id: &str) -> Option<&'static CropDef> {
    CROPS.iter().find(|c| c.seeds.contains(&seed_id))
}

/// Returns the probabilistic bonus drops for a `sky_orchards:<tier>_sapling` crop.
///
/// The primary drop (`<tier>_acorn`, 1× guaranteed) is emitted separately via `CropDef::primary_drop`.
/// These entries add:
/// - `<tier>_acorn` (1, 75% chance -> 1–2 total acorns per harvest)
/// - `<tier>_resin` (1, 50% chance)
/// - `<tier>_sapling` (1, 10% chance)
/// - `minecraft:stick` (1, 50% chance)
pub fn sky_orchards_bonus_drops(crop_id: &str) -> Option<Vec<CropDrop>> {
    let tier = crop_id
        .strip_prefix("sky_orchards:")?
        .strip_suffix("_sapling")?;
    if !SKY_ORCHARD_TIERS.iter().any(|t| t.tier == tier) {
        return None;
    }
    Some(vec![
        CropDrop {
            item_id: format!("sky_orchards:{tier}_acorn"),
            count: 1,
            chance: 0.75,
        },
        CropDrop {
            item_id: format!("sky_orchards:{tier}_resin"),
            count: 1,
            chance: 0.50,
        },
        CropDrop {
            item_id: format!("sky_orchards:{tier}_sapling"),
            count: 1,
            chance: 0.10,
        },
        CropDrop {
            item_id: "minecraft:stick".to_owned(),
            count: 1,
            chance: 0.50,
        },
    ])
}

/// Expand soil category names (e.g. `"dirt"`, `"sand"`, `"nether"`, `"water"`) and explicit
/// namespaced soil IDs into a deduplicated list of soil item IDs.
pub fn expand_soil_categories(entries: &[String]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut push_unique = |id: &str| {
        if !out.iter().any(|existing| existing == id) {
            out.push(id.to_owned());
        }
    };
    for raw in entries {
        let entry = raw.trim();
        if entry.is_empty() {
            continue;
        }
        if entry.contains(':') {
            push_unique(entry);
            continue;
        }
        match entry.to_ascii_lowercase().as_str() {
            "dirt" | "sapling" | "grass" => {
                for s in SAPLING_SOILS {
                    push_unique(s);
                }
            }
            "sand" => {
                for s in ["minecraft:sand", "minecraft:red_sand"] {
                    push_unique(s);
                }
            }
            "nether" | "fungus" => {
                for s in [
                    "minecraft:crimson_nylium",
                    "minecraft:dirt",
                    "minecraft:farmland",
                    "minecraft:mycelium",
                    "minecraft:netherrack",
                    "minecraft:soul_soil",
                    "minecraft:warped_nylium",
                ] {
                    push_unique(s);
                }
            }
            "soul" => {
                for s in ["minecraft:soul_sand", "minecraft:soul_soil"] {
                    push_unique(s);
                }
            }
            "water" | "aquatic" => {
                for s in [
                    "minecraft:axolotl_bucket",
                    "minecraft:cod_bucket",
                    "minecraft:pufferfish_bucket",
                    "minecraft:salmon_bucket",
                    "minecraft:tadpole_bucket",
                    "minecraft:tropical_fish_bucket",
                    "minecraft:water_bucket",
                ] {
                    push_unique(s);
                }
            }
            "end" => push_unique("minecraft:end_stone"),
            "sculk" => {
                for s in ["minecraft:sculk", "minecraft:sculk_catalyst"] {
                    push_unique(s);
                }
            }
            "jungle" => {
                for s in ["minecraft:jungle_log", "minecraft:jungle_wood"] {
                    push_unique(s);
                }
            }
            "stone" => {
                for s in [
                    "minecraft:andesite",
                    "minecraft:deepslate",
                    "minecraft:diorite",
                    "minecraft:granite",
                    "minecraft:stone",
                    "minecraft:tuff",
                ] {
                    push_unique(s);
                }
            }
            "snow" => {
                for s in [
                    "minecraft:powder_snow_bucket",
                    "minecraft:snow",
                    "minecraft:snow_block",
                    "minecraft:snowball",
                ] {
                    push_unique(s);
                }
            }
            _ => {}
        }
    }
    out
}

/// Unified crop lookup result covering both built-in catalog crops and config-defined custom crops.
#[derive(Debug, Clone, PartialEq)]
pub enum CropMatch<'a> {
    Builtin(&'static CropDef),
    Custom(&'a crate::config::CustomCropDef),
}

impl<'a> CropMatch<'a> {
    pub fn id(&self) -> &str {
        match self {
            Self::Builtin(c) => c.id,
            Self::Custom(c) => &c.seed,
        }
    }

    pub fn display_block(&self) -> &str {
        match self {
            Self::Builtin(c) => c.id,
            Self::Custom(c) => c.display_block.as_deref().unwrap_or(&c.seed),
        }
    }

    pub fn grow_time(&self) -> i32 {
        match self {
            Self::Builtin(c) => c.grow_time,
            Self::Custom(c) => c.growth_ticks,
        }
    }

    pub fn accepts_soil(&self, soil_id: &str) -> bool {
        match self {
            Self::Builtin(c) => crop_accepts_soil(c, soil_id),
            Self::Custom(c) => c.valid_soils.iter().any(|s| s == soil_id),
        }
    }
}

/// Resolve a seed item ID against config-defined custom crops first (allowing modpack overrides),
/// then the built-in catalog (vanilla crops, vanilla saplings, and Sky Orchards saplings).
pub fn resolve_crop_by_seed<'a>(
    seed_id: &str,
    custom_crops: &'a [crate::config::CustomCropDef],
) -> Option<CropMatch<'a>> {
    if let Some(custom) = custom_crops.iter().find(|c| c.seed == seed_id) {
        return Some(CropMatch::Custom(custom));
    }
    find_crop_by_seed(seed_id).map(CropMatch::Builtin)
}

/// Resolve a seed item ID to its canonical crop ID used for 3D block rendering.
pub fn crop_block_display_id_from_seed(seed_id: &str) -> &str {
    find_crop_by_seed(seed_id)
        .map(|c| c.id)
        .unwrap_or_else(|| seed_id.strip_prefix("minecraft:").unwrap_or(seed_id))
}

pub fn crop_accepts_soil(crop: &CropDef, soil_id: &str) -> bool {
    crop.valid_soils.contains(&soil_id)
}

pub fn find_interaction(held_id: &str, soil_id: &str) -> Option<&'static PotInteractionDef> {
    let is_shovel = held_id.ends_with("_shovel");
    let is_hoe = held_id.ends_with("_hoe");
    POT_INTERACTIONS.iter().find(|i| {
        i.valid_soils.contains(&soil_id)
            && ((i.held_is_shovel && is_shovel)
                || (i.held_is_hoe && is_hoe)
                || i.held_item == Some(held_id))
    })
}
