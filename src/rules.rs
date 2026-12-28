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
