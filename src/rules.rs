//! Pure, zero-OS, dual-target (desktop + wasm + Android/iOS mobile) Botany Pots rules.
//!
//! Faithfully mirrors Botany Pots 21.1.44 (LGPL-2.1-only):
//! - `AbstractBotanyPotBlockEntity.java`: 15 slots (soil=0, seed=1, tool=2, storage=3..15)
//! - `BotanyPotBlockEntity.java`: tick progression, grow cooldown (5), bonemeal cooldown,
//!   comparator signal (0..=15), hopper auto-harvest & downward export, waxed freeze
//! - `Helpers.java`: exact `getRequiredGrowthTicks`, `getTotalYield`, `determineRollCount`
//! - `BasicFertilizer.java`: `max_bonemealable_ticks = required - 20`, ranged 400..=600 ticks
//! - `Gameplay.java`: config defaults & safe bounds clamping

use crate::config::GameplayConfig;

/// Slot indices matching `AbstractBotanyPotBlockEntity.java`.
pub const SOIL_SLOT: usize = 0;
pub const SEED_SLOT: usize = 1;
pub const TOOL_SLOT: usize = 2;
pub const STORAGE_START: usize = 3;
pub const SLOT_COUNT: usize = 15;
pub const STORAGE_LEN: usize = SLOT_COUNT - STORAGE_START;

/// Exact cooldown after hitting maturity (`BotanyPotBlockEntity.java:149`).
pub const POST_HARVEST_GROW_COOLDOWN: i32 = 5;

/// Exact margin preventing bone meal from skipping the last second (`BasicFertilizer.java:78`).
pub const BONEMEAL_READY_MARGIN_TICKS: i32 = 20;

/// Default bone meal growth range (`data/botanypots/recipe/minecraft/fertilizer/bone_meal.json`).
pub const BONE_MEAL_MIN_TICKS: i32 = 400;
pub const BONE_MEAL_MAX_TICKS: i32 = 600;
pub const DEFAULT_BONEMEAL_COOLDOWN: i32 = 5;

/// Default crop grow time when unspecified (`BlockDerivedCrop.java:100`).
pub const DEFAULT_CROP_GROW_TIME: i32 = 1200;

/// Three pot variants matching `PotType`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PotType {
    /// Player right-clicks to harvest when mature.
    Basic,
    /// Auto-harvests into internal storage slots 3..15 and exports downward.
    Hopper,
    /// Display-only pot: growth is frozen indefinitely (`Float::MAX`).
    Waxed,
}

impl PotType {
    /// Classify a `botanypots:*` block id path into its pot type.
    pub fn from_block_path(path: &str) -> Option<Self> {
        if path.ends_with("_waxed_botany_pot") {
            Some(Self::Waxed)
        } else if path.ends_with("_hopper_botany_pot") {
            Some(Self::Hopper)
        } else if path.ends_with("_botany_pot") {
            Some(Self::Basic)
        } else {
            None
        }
    }

    pub fn is_hopper(self) -> bool {
        self == Self::Hopper
    }

    pub fn is_waxed(self) -> bool {
        self == Self::Waxed
    }
}

/// Exact formula from `Helpers.getRequiredGrowthTicks`.
///
/// Guards against zero/negative total modifier so invalid configs cannot divide by zero or
/// produce NaN/infinite tick requirements.
pub fn required_growth_ticks(
    crop_time: i32,
    soil_growth_mod: f32,
    tool_efficiency_level: u32,
    pot_growth_mod: f32,
    cfg: &GameplayConfig,
) -> i32 {
    let base_crop = crop_time.max(1) as f32;
    let total_mod = cfg.global_growth_modifier
        + soil_growth_mod
        + (tool_efficiency_level as f32) * cfg.efficiency_growth_modifier
        + pot_growth_mod;
    let safe_mod = if total_mod.is_finite() && total_mod > 0.01 {
        total_mod
    } else {
        0.01
    };
    (base_crop / safe_mod).floor().max(1.0) as i32
}

/// Exact formula from `Helpers.getTotalYield`.
pub fn total_yield(base_yield: f32, yield_scale: f32, soil_yield_mod: f32, pot_yield_mod: f32) -> f32 {
    let raw = base_yield + yield_scale * (pot_yield_mod + soil_yield_mod);
    if raw.is_finite() && raw > 0.0 {
        raw
    } else {
        0.0
    }
}

/// Exact probabilistic roll count from `Helpers.determineRollCount`.
/// `rng_unit` must be in `[0.0, 1.0)`.
pub fn determine_roll_count(chance: f32, rng_unit: f32) -> u32 {
    if !chance.is_finite() || chance <= 0.0 {
        return 0;
    }
    let guaranteed = chance.floor() as u32;
    let remainder = chance % 1.0;
    let u = rng_unit.clamp(0.0, 0.999_999);
    if u < remainder {
        guaranteed + 1
    } else {
        guaranteed
    }
}

/// Exact comparator signal from `BotanyPotBlockEntity.tickPot`.
pub fn comparator_level(growth_ticks: f32, required_ticks: i32) -> u8 {
    if required_ticks <= 0 || growth_ticks <= 0.0 {
        return 0;
    }
    if growth_ticks >= required_ticks as f32 {
        return 15;
    }
    let scaled = (14.0 * (growth_ticks / required_ticks as f32)).ceil() as i32;
    scaled.clamp(1, 14) as u8
}

/// Exact bone meal growth step from `BasicFertilizer.apply`.
///
/// Returns `Some(new_growth_ticks)` when fertilizer applies, or `None` when cooldown is active,
/// `required_ticks <= 20`, or the crop is already at/above `required_ticks - 20`.
pub fn apply_fertilizer_growth(
    current_growth: f32,
    required_ticks: i32,
    bonemeal_cooldown: i32,
    rng_unit: f32,
    min_growth: i32,
    max_growth: i32,
) -> Option<f32> {
    if bonemeal_cooldown > 0 || required_ticks <= BONEMEAL_READY_MARGIN_TICKS {
        return None;
    }
    let cap = (required_ticks - BONEMEAL_READY_MARGIN_TICKS) as f32;
    if current_growth >= cap {
        return None;
    }
    let lo = min_growth.min(max_growth).max(0);
    let hi = max_growth.max(lo);
    let span = (hi - lo + 1) as f32;
    let bonus = lo as f32 + (rng_unit.clamp(0.0, 0.999_999) * span).floor();
    Some((current_growth + bonus).min(cap))
}

/// Pure tick outcome for a single pot simulation step.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TickOutcome {
    pub harvested: bool,
    pub comparator: u8,
    pub should_export: bool,
}

/// Pure, side-effect-free simulation state for one Botany Pot (`BotanyPotBlockEntity`).
#[derive(Debug, Clone, PartialEq)]
pub struct PotState {
    pub pot_type: PotType,
    pub growth_time: f32,
    pub comparator_level: u8,
    pub grow_cooldown: i32,
    pub export_cooldown: i32,
    pub bonemeal_cooldown: i32,
}

impl PotState {
    pub fn new(pot_type: PotType) -> Self {
        Self {
            pot_type,
            growth_time: if pot_type.is_waxed() { f32::MAX } else { 0.0 },
            comparator_level: 0,
            grow_cooldown: 0,
            export_cooldown: 0,
            bonemeal_cooldown: 0,
        }
    }

    pub fn reset(&mut self) {
        self.growth_time = if self.pot_type.is_waxed() { f32::MAX } else { 0.0 };
        self.comparator_level = 0;
        self.bonemeal_cooldown = 0;
    }

    pub fn can_harvest(&self, has_soil: bool, has_crop: bool, required_ticks: i32) -> bool {
        !self.pot_type.is_waxed()
            && has_soil
            && has_crop
            && required_ticks > 0
            && self.growth_time >= required_ticks as f32
    }

    pub fn can_bonemeal(&self) -> bool {
        !self.pot_type.is_waxed() && self.bonemeal_cooldown <= 0
    }

    /// Advance one server tick (`BotanyPotBlockEntity.tickPot`).
    pub fn tick(
        &mut self,
        has_soil: bool,
        has_crop: bool,
        required_ticks: i32,
        export_interval_ticks: i32,
    ) -> TickOutcome {
        if self.pot_type.is_waxed() {
            self.growth_time = f32::MAX;
            return TickOutcome {
                harvested: false,
                comparator: self.comparator_level,
                should_export: false,
            };
        }

        if self.bonemeal_cooldown > 0 {
            self.bonemeal_cooldown -= 1;
        }

        let mut harvested = false;
        if has_soil && has_crop && required_ticks > 0 {
            if self.grow_cooldown > 0 {
                self.grow_cooldown -= 1;
            }
            if self.grow_cooldown <= 0 {
                self.growth_time += 1.0;
                if self.growth_time >= required_ticks as f32 {
                    self.comparator_level = 15;
                    self.grow_cooldown = POST_HARVEST_GROW_COOLDOWN;
                    if self.pot_type.is_hopper() {
                        harvested = true;
                        self.growth_time = 0.0;
                    }
                } else {
                    self.comparator_level = comparator_level(self.growth_time, required_ticks);
                }
            }
        }

        let mut should_export = false;
        if self.pot_type.is_hopper() {
            self.export_cooldown -= 1;
            if self.export_cooldown <= 0 {
                should_export = true;
                self.export_cooldown = export_interval_ticks.max(1);
            }
        }

        TickOutcome {
            harvested,
            comparator: self.comparator_level,
            should_export,
        }
    }

    /// Serialize compactly to a `key=value` string safe for attachments / NBT without extra crates.
    pub fn encode(&self) -> String {
        format!(
            "gt={:.2};cl={};gc={};ec={};bc={}",
            if self.growth_time.is_finite() {
                self.growth_time
            } else {
                -1.0
            },
            self.comparator_level,
            self.grow_cooldown,
            self.export_cooldown,
            self.bonemeal_cooldown
        )
    }

    /// Parse state safely, falling back cleanly on malformed/untrusted input.
    pub fn decode(pot_type: PotType, raw: &str) -> Self {
        let mut st = Self::new(pot_type);
        if pot_type.is_waxed() {
            return st;
        }
        for pair in raw.split(';') {
            let Some((k, v)) = pair.split_once('=') else {
                continue;
            };
            match k {
                "gt" => {
                    if let Ok(x) = v.parse::<f32>()
                        && x.is_finite()
                        && x >= 0.0
                    {
                        st.growth_time = x;
                    }
                }
                "cl" => {
                    if let Ok(x) = v.parse::<u8>() {
                        st.comparator_level = x.min(15);
                    }
                }
                "gc" => {
                    if let Ok(x) = v.parse::<i32>() {
                        st.grow_cooldown = x.clamp(0, 200);
                    }
                }
                "ec" => {
                    if let Ok(x) = v.parse::<i32>() {
                        st.export_cooldown = x.clamp(0, 200);
                    }
                }
                "bc" => {
                    if let Ok(x) = v.parse::<i32>() {
                        st.bonemeal_cooldown = x.clamp(0, 200);
                    }
                }
                _ => {}
            }
        }
        st
    }
}

/// Quantized visual growth stage (`0..=8`) so 3D renderer updates smoothly without syncing every tick.
pub fn visual_growth_stage(growth_ticks: f32, required_ticks: i32, is_waxed: bool) -> i32 {
    if is_waxed {
        return 8;
    }
    if required_ticks <= 0 || growth_ticks <= 0.0 {
        return 0;
    }
    if growth_ticks >= required_ticks as f32 {
        return 8;
    }
    ((growth_ticks / required_ticks as f32) * 8.0)
        .floor()
        .clamp(0.0, 7.0) as i32
}

/// 3D display resolution for soil items (maps bucket items to fluid or block visuals).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SoilDisplay<'a> {
    Block(&'a str),
    Fluid(&'static str, Option<u32>),
}

pub fn resolve_soil_display(soil_id: &str) -> SoilDisplay<'_> {
    match soil_id {
        "minecraft:water_bucket"
        | "minecraft:cod_bucket"
        | "minecraft:salmon_bucket"
        | "minecraft:tropical_fish_bucket"
        | "minecraft:pufferfish_bucket"
        | "minecraft:axolotl_bucket"
        | "minecraft:tadpole_bucket" => SoilDisplay::Fluid("minecraft:water", Some(0xFF3F_76E4)),
        "minecraft:lava_bucket" => SoilDisplay::Fluid("minecraft:lava", None),
        "minecraft:powder_snow_bucket" => SoilDisplay::Block("minecraft:powder_snow"),
        "minecraft:snowball" => SoilDisplay::Block("minecraft:snow_block"),
        other => SoilDisplay::Block(other),
    }
}

/// Returns `(block_id, optional_max_age)` for rendering a crop block inside the pot.
///
/// Namespaced crop IDs (such as `sky_orchards:dirt_sapling` or config-defined custom crops)
/// are preserved as-is; un-namespaced vanilla IDs are prefixed with `minecraft:`.
pub fn crop_block_display(crop_id: &str) -> (String, Option<u8>) {
    let block = if crop_id.contains(':') {
        crop_id.to_owned()
    } else {
        format!("minecraft:{crop_id}")
    };
    let max_age = match crop_id {
        "wheat" | "carrots" | "potatoes" => Some(7),
        "beetroots" | "nether_wart" | "sweet_berry_bush" => Some(3),
        "cocoa" => Some(2),
        "torchflower" => Some(1),
        _ => None,
    };
    (block, max_age)
}

/// True for crops rendered as full 16x16 cube blocks (scaled down to fit inside the pot cavity).
pub fn is_full_cube_crop(crop_id: &str) -> bool {
    matches!(
        crop_id,
        "melon"
            | "pumpkin"
            | "cactus"
            | "chorus_flower"
            | "moss_block"
            | "sculk"
            | "sculk_catalyst"
            | "sculk_sensor"
            | "sculk_shrieker"
    )
}

/// Compute crop scale factor inside the pot cavity.
///
/// - Cross/plant crops (wheat, saplings, flowers, etc.) follow `BotanyPotRenderer.java`'s `0.40`
///   sprout base and grow smoothly to `0.72` so they stay clearly visible from tick 0.
/// - Full-cube crops (melon, pumpkin, cactus, etc.) stay inside the `10/16 = 0.625` inner cavity.
pub fn crop_render_scale(progress: f32) -> f32 {
    0.40 + 0.32 * progress.clamp(0.0, 1.0)
}

pub fn crop_render_scale_for(crop_id: &str, progress: f32) -> f32 {
    let p = progress.clamp(0.0, 1.0);
    if is_full_cube_crop(crop_id) {
        0.30 + 0.26 * p
    } else {
        crop_render_scale(p)
    }
}

/// Secondary bonus drops mirroring iconic vanilla crop loot tables + Skyblock tree saplings.
pub fn extra_harvest_drops(crop_id: &str) -> &'static [(&'static str, u32)] {
    match crop_id {
        "wheat" => &[("minecraft:wheat_seeds", 1)],
        "beetroots" => &[("minecraft:beetroot_seeds", 1)],
        "melon" => &[("minecraft:melon_slice", 2)],
        "sweet_berry_bush" => &[("minecraft:sweet_berries", 1)],
        "acacia_sapling" => &[
            ("minecraft:stick", 1),
            ("minecraft:acacia_sapling", 1),
            ("minecraft:acacia_leaves", 1),
        ],
        "birch_sapling" => &[
            ("minecraft:stick", 1),
            ("minecraft:birch_sapling", 1),
            ("minecraft:birch_leaves", 1),
        ],
        "cherry_sapling" => &[
            ("minecraft:stick", 1),
            ("minecraft:cherry_sapling", 1),
            ("minecraft:cherry_leaves", 1),
        ],
        "dark_oak_sapling" => &[
            ("minecraft:stick", 1),
            ("minecraft:dark_oak_sapling", 1),
            ("minecraft:apple", 1),
            ("minecraft:dark_oak_leaves", 1),
        ],
        "jungle_sapling" => &[
            ("minecraft:stick", 1),
            ("minecraft:jungle_sapling", 1),
            ("minecraft:jungle_leaves", 1),
        ],
        "mangrove_propagule" => &[
            ("minecraft:stick", 1),
            ("minecraft:mangrove_propagule", 1),
            ("minecraft:mangrove_leaves", 1),
        ],
        "oak_sapling" => &[
            ("minecraft:stick", 1),
            ("minecraft:oak_sapling", 1),
            ("minecraft:apple", 1),
            ("minecraft:oak_leaves", 1),
        ],
        "pale_oak_sapling" => &[
            ("minecraft:stick", 1),
            ("minecraft:pale_oak_sapling", 1),
            ("minecraft:pale_oak_leaves", 1),
        ],
        "spruce_sapling" => &[
            ("minecraft:stick", 1),
            ("minecraft:spruce_sapling", 1),
            ("minecraft:spruce_leaves", 1),
        ],
        _ => &[],
    }
}

/// Parse `minecraft:efficiency` enchantment level (`0..=10`) from a serialized item NBT string.
pub fn parse_efficiency_level_from_nbt_debug(nbt_debug: &str) -> u32 {
    let Some(idx) = nbt_debug.find("minecraft:efficiency") else {
        return 0;
    };
    let tail = &nbt_debug[idx + "minecraft:efficiency".len()..];
    // Search the next ~40 chars for the first small integer level (1..=10)
    let window = &tail[..tail.len().min(40)];
    let mut num = String::new();
    for ch in window.chars() {
        if ch.is_ascii_digit() {
            num.push(ch);
        } else if !num.is_empty() {
            break;
        }
    }
    num.parse::<u32>().ok().unwrap_or(1).clamp(1, 10)
}

/// Exact GUI slot coordinates matching `BotanyPotMenu.java` (18 slots total for `generic_9x2`;
/// slots 15..18 are always `None` / hidden).
pub fn gui_slot_positions(is_hopper: bool) -> Vec<Option<[f32; 2]>> {
    let mut slots = vec![None; 18];
    let x_off = if is_hopper { 44.0 } else { 80.0 };
    slots[SOIL_SLOT] = Some([x_off, 48.0]);
    slots[SEED_SLOT] = Some([x_off, 22.0]);
    if is_hopper {
        slots[TOOL_SLOT] = Some([18.0, 35.0]);
        for row in 0..3 {
            for col in 0..4 {
                let idx = STORAGE_START + row * 4 + col;
                slots[idx] = Some([80.0 + (col as f32) * 18.0, 17.0 + (row as f32) * 18.0]);
            }
        }
    }
    slots
}
