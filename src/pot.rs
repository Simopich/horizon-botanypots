//! Full Horizon runtime adapter (`BlockPart` + `BlockEntityPart`) for Botany Pots.
//!
//! Features implemented:
//! - Full 15-slot GUI (`screen`, `screen_draw`, `screen_tooltip`, `menu_quick_move`, `can_place_item`)
//!   matching `BotanyPotMenu.java` slot coordinates pixel-for-pixel
//! - Full 3D in-world `BlockEntityRenderer` (`block_entity_submit` + `block_entity_render_bounding_box`
//!   + `block_entity_update_tag`): renders real soil block / water & lava `fluid_box` + growing crop
//!     scaled smoothly by progress with real `age` state properties & GPU `keep()` caching
//! - Full Hopper automation: auto-harvest into slots 3..15 + downward `ITEMS` export in `block_entity_tick_post`
//! - Exact bone meal particles (`level_event(2011)`) + sounds + multi-drop harvest + efficiency level parsing
//! - Pure `horizon-mod-api` (Desktop native/wasm, Android ARM64/Vulkan, best-effort iOS ARM64/Metal)

use std::sync::RwLock;

use mod_api::{
    AnalogOutputEvent, BlockClick, BlockEntityPart, BlockEntityRenderBoundingBoxEvent,
    BlockEntitySubmitEvent, BlockEntityTickEvent, BlockEntityTickPostEvent, BlockEntityTickReply,
    BlockEntityTicksEvent, BlockEntityUpdateTagEvent, BlockPart, CanPlaceItemEvent, ClientHost,
    Compound, Direction, Flow, FluidBoxOptions, FluidStack, GameMode, Hand, Host, HostTransaction,
    ITEMS, Identifier, InteractionResult, ItemDisplayContext, ItemKey, ItemStack, LevelHost,
    MenuQuickMoveEvent, PlayerRef, Screen, ScreenDrawEvent, ScreenEvent, ScreenTooltipEvent,
    ServerHost, SoundSource, Tag, UseItemOnEvent, UseWithoutItemEvent, move_resources,
};

use crate::catalog::{
    CropMatch, POT_BLOCK_PATHS, crop_block_display_id_from_seed, find_interaction, find_soil,
    resolve_crop_by_seed, sky_orchards_bonus_drops,
};
use crate::config::GameplayConfig;
use crate::rules::{
    BONE_MEAL_MAX_TICKS, BONE_MEAL_MIN_TICKS, DEFAULT_BONEMEAL_COOLDOWN, PotState, PotType,
    SEED_SLOT, SLOT_COUNT, SOIL_SLOT, STORAGE_START, SoilDisplay, TOOL_SLOT,
    apply_fertilizer_growth, crop_block_display, crop_render_scale_for, determine_roll_count,
    extra_harvest_drops, gui_slot_positions, parse_efficiency_level_from_nbt_debug,
    required_growth_ticks, resolve_soil_display, total_yield, visual_growth_stage,
};

/// Data-slot indices stored inside `ModBlockEntityFields::data` and synced to the GUI screen.
const DATA_GROWTH: usize = 0;
const DATA_REQUIRED: usize = 1;
const DATA_COMPARATOR: usize = 2;
const DATA_GROW_COOLDOWN: usize = 3;
const DATA_EXPORT_COOLDOWN: usize = 4;
const DATA_BONEMEAL_COOLDOWN: usize = 5;
const DATA_VISUAL_STAGE: usize = 6;
const DATA_EXPORT_READY: usize = 7;
const DATA_LEN: usize = 8;

/// NBT keys sent via `block_entity_update_tag` for the 3D `BlockEntityRenderer`.
const NBT_SOIL: &str = "bp_soil";
const NBT_CROP: &str = "bp_crop";
const NBT_GROWTH: &str = "bp_growth";
const NBT_REQUIRED: &str = "bp_required";
const NBT_VALID: &str = "bp_valid";

/// Inner hollow cavity of `template/pot.json` is `[3..13, 1..8, 3..13]` (outer is `[2..14, 0..8, 2..14]`).
/// Slight inward inset eliminates Z-fighting against both inner walls and inner floor on all GPUs.
const SOIL_MIN_XZ: f32 = 0.1895;
const SOIL_MAX_XZ: f32 = 0.8105;
const SOIL_SIZE_XZ: f32 = SOIL_MAX_XZ - SOIL_MIN_XZ;
const SOIL_MIN_Y: f32 = 0.065625;
const SOIL_MAX_Y: f32 = 0.4375;
const SOIL_SIZE_Y: f32 = SOIL_MAX_Y - SOIL_MIN_Y;

/// Progress bar geometry in GUI pixels (matches `BotanyPotScreen`).
const BAR_X_HOPPER: f32 = 64.0;
const BAR_X_BASIC: f32 = 104.0;
const BAR_Y: f32 = 22.0;
const BAR_W: f32 = 8.0;
const BAR_H: f32 = 42.0;

/// Live gameplay configuration updated by `config_loading` / `config_reloading`.
static LIVE_CONFIG: RwLock<Option<GameplayConfig>> = RwLock::new(None);

pub fn apply_config_text(text: &str) {
    let parsed = GameplayConfig::parse(text);
    if let Ok(mut guard) = LIVE_CONFIG.write() {
        *guard = Some(parsed);
    }
}

pub fn current_config() -> GameplayConfig {
    LIVE_CONFIG
        .read()
        .ok()
        .and_then(|g| g.clone())
        .unwrap_or_default()
}

/// Shared Part attached to all 183 Botany Pot blocks via `botanypots:botany_pot`.
#[derive(Clone, Copy)]
pub struct BotanyPotPart;

impl BotanyPotPart {
    fn pot_type_for_block(block_id: &str) -> PotType {
        let path = block_id.strip_prefix("botanypots:").unwrap_or(block_id);
        PotType::from_block_path(path).unwrap_or(PotType::Basic)
    }

    fn lookup_item_key(host: &dyn Host, item_id: &str) -> Option<ItemKey> {
        let id = Identifier::parse(item_id).ok()?;
        host.item_key(&id)
    }

    fn ensure_items(items: &mut Vec<Option<ItemStack>>) {
        if items.len() < SLOT_COUNT {
            items.resize(SLOT_COUNT, None);
        }
    }

    fn ensure_data(data: &mut Vec<i32>) {
        if data.len() < DATA_LEN {
            data.resize(DATA_LEN, 0);
        }
    }

    fn pot_state_from_data(pot_type: PotType, data: &[i32]) -> PotState {
        let get = |i: usize| data.get(i).copied().unwrap_or(0);
        PotState {
            pot_type,
            growth_time: if pot_type.is_waxed() {
                f32::MAX
            } else {
                get(DATA_GROWTH).max(0) as f32
            },
            comparator_level: get(DATA_COMPARATOR).clamp(0, 15) as u8,
            grow_cooldown: get(DATA_GROW_COOLDOWN).max(0),
            export_cooldown: get(DATA_EXPORT_COOLDOWN).max(0),
            bonemeal_cooldown: get(DATA_BONEMEAL_COOLDOWN).max(0),
        }
    }

    fn write_pot_state(
        data: &mut [i32],
        state: &PotState,
        required: i32,
        stage: i32,
        export_ready: bool,
    ) {
        if data.len() < DATA_LEN {
            return;
        }
        data[DATA_GROWTH] = if state.growth_time.is_finite() {
            state.growth_time.max(0.0) as i32
        } else {
            -1
        };
        data[DATA_REQUIRED] = required.max(0);
        data[DATA_COMPARATOR] = i32::from(state.comparator_level.min(15));
        data[DATA_GROW_COOLDOWN] = state.grow_cooldown.max(0);
        data[DATA_EXPORT_COOLDOWN] = state.export_cooldown.max(0);
        data[DATA_BONEMEAL_COOLDOWN] = state.bonemeal_cooldown.max(0);
        data[DATA_VISUAL_STAGE] = stage;
        data[DATA_EXPORT_READY] = i32::from(export_ready);
    }

    fn next_unit_rng(pos: [i32; 3], seed: i32) -> f32 {
        let mut x = (pos[0] as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
            ^ (pos[1] as u64).wrapping_mul(0xBF58_476D_1CE4_E5B9)
            ^ (pos[2] as u64).wrapping_mul(0x94D0_49BB_1331_11EB)
            ^ (seed as u64).wrapping_mul(0x517C_C1B7_2722_0A95);
        x ^= x >> 30;
        x = x.wrapping_mul(0xBF58_476D_1CE4_E5B9);
        x ^= x >> 27;
        ((x >> 40) as f32) / ((1u32 << 24) as f32)
    }

    fn collect_harvest_drops(
        crop: &CropMatch<'_>,
        rolls: u32,
        pos: [i32; 3],
        rng_seed: i32,
    ) -> Vec<(String, u32)> {
        let mut out = Vec::new();
        if rolls == 0 {
            return out;
        }
        match crop {
            CropMatch::Builtin(c) => {
                out.push((c.primary_drop.to_owned(), rolls));
                if let Some(bonus_drops) = sky_orchards_bonus_drops(c.id) {
                    for (idx, drop) in bonus_drops.into_iter().enumerate() {
                        if drop.chance >= 1.0
                            || Self::next_unit_rng(
                                pos,
                                rng_seed.wrapping_add((idx as i32).wrapping_mul(31) + 7),
                            ) < drop.chance
                        {
                            out.push((drop.item_id, drop.count.saturating_mul(rolls)));
                        }
                    }
                } else {
                    for (extra_id, extra_n) in extra_harvest_drops(c.id) {
                        out.push(((*extra_id).to_owned(), extra_n.saturating_mul(rolls)));
                    }
                }
            }
            CropMatch::Custom(c) => {
                for (idx, drop) in c.drops.iter().enumerate() {
                    if drop.chance >= 1.0
                        || Self::next_unit_rng(
                            pos,
                            rng_seed.wrapping_add((idx as i32).wrapping_mul(31) + 7),
                        ) < drop.chance
                    {
                        out.push((drop.item_id.clone(), drop.count.saturating_mul(rolls)));
                    }
                }
            }
        }
        out
    }

    fn insert_into_storage(
        host: &dyn ServerHost,
        items: &mut [Option<ItemStack>],
        item_id: &str,
        mut count: u32,
    ) {
        let Some(key) = Self::lookup_item_key(host, item_id) else {
            return;
        };
        let max_stack = host.max_stack_size(key).unwrap_or(64);
        for slot in items.iter_mut().skip(STORAGE_START) {
            if count == 0 {
                break;
            }
            if let Some(existing) = slot.as_mut()
                && existing.item() == key
                && existing.count() < max_stack
            {
                let add = (max_stack - existing.count()).min(count);
                if existing.set_count(existing.count() + add).is_ok() {
                    count -= add;
                }
            }
        }
        for slot in items.iter_mut().skip(STORAGE_START) {
            if count == 0 {
                break;
            }
            if slot.is_none() {
                let put = max_stack.min(count);
                if let Some(st) = ItemStack::new(key, put) {
                    *slot = Some(st);
                    count -= put;
                }
            }
        }
    }

    fn is_harvest_tool(item_id: &str) -> bool {
        item_id.ends_with("_hoe")
            || item_id.ends_with("_axe")
            || item_id.ends_with("_pickaxe")
            || item_id.ends_with("_shovel")
            || item_id.ends_with("_sword")
            || item_id == "minecraft:shears"
    }

    fn tool_efficiency_level(host: &dyn Host, tool: Option<&ItemStack>) -> u32 {
        let Some(stack) = tool else {
            return 0;
        };
        let nbt = format!("{:?}", stack.to_nbt(host));
        parse_efficiency_level_from_nbt_debug(&nbt)
    }

    fn maybe_damage_tool(tool_slot: &mut Option<ItemStack>, cfg: &GameplayConfig) {
        if !cfg.damage_harvest_tool {
            return;
        }
        let Some(stack) = tool_slot.as_mut() else {
            return;
        };
        let new_dmg = stack.damage().saturating_add(1);
        stack.set_damage(new_dmg);
    }

    fn set_player_hand(
        host: &mut dyn ServerHost,
        player: PlayerRef,
        hand: Hand,
        stack: Option<ItemStack>,
    ) {
        let slot = match hand {
            Hand::Main => player.selected_slot(host),
            Hand::Off => Some(40),
        };
        if let Some(s) = slot {
            let _ = player.set_inventory_slot(host, s as u32, stack);
        }
    }

    fn spawn_drop(
        host: &mut dyn ServerHost,
        level: mod_api::LevelRef,
        pos: [i32; 3],
        item_id: &str,
        count: u32,
    ) {
        if count == 0 {
            return;
        }
        if let Some(key) = Self::lookup_item_key(host, item_id)
            && let Some(stack) = ItemStack::new(key, count)
        {
            let _ = level.pop_resource(host, pos, stack);
        }
    }

    fn nbt_str(nbt: &Compound, key: &str) -> Option<String> {
        match nbt.get(&key.into()) {
            Some(Tag::String(s)) => {
                let val = s.to_string_lossy();
                if val.is_empty() { None } else { Some(val) }
            }
            _ => None,
        }
    }

    fn nbt_i32(nbt: &Compound, key: &str) -> i32 {
        match nbt.get(&key.into()) {
            Some(Tag::Int(n)) => *n,
            _ => 0,
        }
    }

    fn write_open_waila_nbt(
        nbt: &mut Compound,
        soil: Option<&str>,
        crop: Option<&str>,
        growth: i32,
        required: i32,
        valid: bool,
        is_waxed: bool,
    ) {
        let mut ow = Compound::new();
        let mut lines = Vec::new();
        if let Some(s) = soil {
            lines.push(Tag::String(format!("Soil: {s}").as_str().into()));
        }
        if let Some(c) = crop {
            lines.push(Tag::String(format!("Crop: {c}").as_str().into()));
        }
        if crop.is_some() && !valid && !is_waxed {
            lines.push(Tag::String("Incompatible soil".into()));
        } else if is_waxed {
            lines.push(Tag::String("Growth: Frozen (Waxed)".into()));
        }
        if !lines.is_empty() {
            ow.insert("lines".into(), Tag::List(lines));
        }
        if !is_waxed && valid && required > 0 {
            let mut bar = Compound::new();
            bar.insert("label".into(), Tag::String("Growth".into()));
            bar.insert("value".into(), Tag::Int(growth.clamp(0, required)));
            bar.insert("max".into(), Tag::Int(required));
            bar.insert("color".into(), Tag::String("#4CAF50".into()));
            ow.insert("bar".into(), Tag::Compound(bar));
        }
        nbt.insert("open_waila".into(), Tag::Compound(ow));
    }

    fn resolve_pot_type_in_tick(host: &dyn ServerHost, pos: [i32; 3], entity_id: &str) -> PotType {
        #[cfg(not(test))]
        {
            let dim = host.dimension();
            if let Some(level) = host.level(dim)
                && let Some(block) = level.block(host, pos)
            {
                let bid = block.id(host);
                if let Some(path) = bid.strip_prefix("botanypots:")
                    && let Some(pt) = PotType::from_block_path(path)
                {
                    return pt;
                }
            }
        }
        #[cfg(test)]
        let _ = (host, pos);
        Self::pot_type_for_block(entity_id)
    }

    fn sync_block_entity(host: &mut dyn ServerHost, pos: [i32; 3]) {
        #[cfg(not(test))]
        host.block_entity_sync(pos);
        #[cfg(test)]
        let _ = (host, pos);
    }

    fn bar_rect(is_hopper: bool) -> [f32; 4] {
        [
            if is_hopper { BAR_X_HOPPER } else { BAR_X_BASIC },
            BAR_Y,
            BAR_W,
            BAR_H,
        ]
    }
}

#[mod_api::horizon_part]
impl BlockPart for BotanyPotPart {
    fn analog_output(&self, _level: &dyn LevelHost, _event: &mut AnalogOutputEvent) {
        // Comparator level is tracked in DATA_COMPARATOR (0..=15).
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        Self::handle_pot_use(host, event.click)
    }

    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        Self::handle_pot_use(host, event.click)
    }
}

impl BotanyPotPart {
    fn handle_pot_use(
        host: &mut dyn ServerHost,
        click: &BlockClick<'_>,
    ) -> Option<InteractionResult> {
        let player = host.player(click.player)?;
        let level = player.level(host)?;
        let pos = click.pos;
        let hand = click.hand;
        let is_creative = player.game_mode(host) == Some(GameMode::Creative);
        let be = host.block_entity(level, pos)?;
        let block_id = level.block(host, pos)?.id(host);
        let pot_type = Self::pot_type_for_block(&block_id);
        let cfg = current_config();

        let mut data = be.data_slots(host).unwrap_or_default();
        Self::ensure_data(&mut data);
        let soil_stack = be.item_slot(host, SOIL_SLOT as u32).ok().flatten();
        let seed_stack = be.item_slot(host, SEED_SLOT as u32).ok().flatten();
        let tool_stack = be.item_slot(host, TOOL_SLOT as u32).ok().flatten();

        let soil_id = soil_stack.as_ref().map(|s| s.item().id(host));
        let seed_id = seed_stack.as_ref().map(|s| s.item().id(host));
        let held_stack = click.stack.cloned();
        let held_id = held_stack.as_ref().map(|s| s.item().id(host));

        let soil_def = soil_id.as_deref().and_then(find_soil);
        let crop_def = seed_id
            .as_deref()
            .and_then(|id| resolve_crop_by_seed(id, &cfg.custom_crops));
        let valid_pair = match (soil_def, crop_def.as_ref()) {
            (Some(s), Some(c)) => c.accepts_soil(s.item_id),
            _ => false,
        };
        let eff_lvl = Self::tool_efficiency_level(host, tool_stack.as_ref());
        let required = if valid_pair {
            required_growth_ticks(
                crop_def.as_ref().unwrap().grow_time(),
                soil_def.unwrap().growth_modifier,
                eff_lvl,
                0.0,
                &cfg,
            )
        } else {
            0
        };
        let mut state = Self::pot_state_from_data(pot_type, &data);

        // 1. Basic pot click-to-harvest when ready
        if pot_type == PotType::Basic
            && state.can_harvest(soil_def.is_some(), valid_pair, required)
        {
            let crop = crop_def.as_ref().unwrap();
            let soil = soil_def.unwrap();
            let y = total_yield(1.0, 1.0, soil.yield_modifier, 0.0);
            let u = Self::next_unit_rng(pos, data[DATA_GROWTH]);
            let rolls = determine_roll_count(y, u);
            let drops = Self::collect_harvest_drops(crop, rolls, pos, data[DATA_GROWTH]);
            state.reset();
            Self::write_pot_state(&mut data, &state, required, 0, false);
            let _ = be.set_data_slots(host, data);
            for (drop_id, drop_n) in drops {
                Self::spawn_drop(host, level, pos, &drop_id, drop_n);
            }
            let at = [pos[0] as f64 + 0.5, pos[1] as f64 + 0.5, pos[2] as f64 + 0.5];
            level.play_sound(host, "minecraft:block.crop.break", at, SoundSource::Blocks, 0.8, 1.0);
            Self::sync_block_entity(host, pos);
            return Some(InteractionResult::Success);
        }

        // 2. Bone meal fertilizer (400..=600 ticks, capped at required - 20) + real particles
        if !pot_type.is_waxed()
            && held_id.as_deref() == Some("minecraft:bone_meal")
            && valid_pair
        {
            let u = Self::next_unit_rng(pos, data[DATA_GROWTH].wrapping_add(17));
            if let Some(new_gt) = apply_fertilizer_growth(
                state.growth_time,
                required,
                state.bonemeal_cooldown,
                u,
                BONE_MEAL_MIN_TICKS,
                BONE_MEAL_MAX_TICKS,
            ) {
                state.growth_time = new_gt;
                state.bonemeal_cooldown = DEFAULT_BONEMEAL_COOLDOWN;
                let stage = visual_growth_stage(state.growth_time, required, false);
                Self::write_pot_state(&mut data, &state, required, stage, false);
                let _ = be.set_data_slots(host, data);
                if !is_creative
                    && let Some(hs) = held_stack
                {
                    Self::set_player_hand(host, player, hand, hs.shrink(1));
                }
                let at = [pos[0] as f64 + 0.5, pos[1] as f64 + 0.5, pos[2] as f64 + 0.5];
                level.level_event(host, 2011, pos, 15);
                level.play_sound(host, "minecraft:item.bone_meal.use", at, SoundSource::Blocks, 1.0, 1.0);
                Self::sync_block_entity(host, pos);
                return Some(InteractionResult::Success);
            }
        }

        // 3. All 6 vanilla pot interactions (shovel / hoe / water_bucket / lava_bucket)
        if !pot_type.is_waxed()
            && let (Some(hid), Some(sid)) = (held_id.as_deref(), soil_id.as_deref())
            && let Some(inter) = find_interaction(hid, sid)
            && let Some(new_soil_key) = Self::lookup_item_key(host, inter.new_soil)
            && let Some(new_soil_stack) = ItemStack::new(new_soil_key, 1)
        {
            let seal = host.transaction_open();
            if let Some(tx) = host.transaction_current() {
                let _ = be.set_item_slot(host, &tx, SOIL_SLOT as u32, Some(new_soil_stack));
                host.transaction_close(&seal, true);
            } else {
                host.transaction_close(&seal, false);
            }
            state.reset();
            Self::write_pot_state(&mut data, &state, 0, 0, false);
            let _ = be.set_data_slots(host, data);
            if let Some(extra) = inter.extra_drop {
                Self::spawn_drop(host, level, pos, extra, 1);
            }
            let sound = if inter.held_is_shovel {
                "minecraft:item.shovel.flatten"
            } else if inter.held_is_hoe {
                "minecraft:item.hoe.till"
            } else {
                "minecraft:block.fire.extinguish"
            };
            let at = [pos[0] as f64 + 0.5, pos[1] as f64 + 0.5, pos[2] as f64 + 0.5];
            level.play_sound(host, sound, at, SoundSource::Blocks, 0.9, 1.0);
            Self::sync_block_entity(host, pos);
            return Some(InteractionResult::Success);
        }

        // 4. Open the real 15-slot Botany Pots GUI screen (just like `BotanyPotBlock.openMenu`)!
        let _ = player.open_menu(host, be);
        Some(InteractionResult::Consume)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for BotanyPotPart {
    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        if let Some(path) = event.block.strip_prefix("botanypots:")
            && POT_BLOCK_PATHS.contains(&path)
        {
            event.ticks = true;
        }
    }

    fn block_entity_update_tag(&self, event: &mut BlockEntityUpdateTagEvent<'_>) -> Option<Compound> {
        let mut tag = Compound::new();
        // Always write bp_soil and bp_crop (empty string when removed) because Horizon merges
        // update tags into the client's existing NBT compound rather than replacing it.
        for key in [NBT_SOIL, NBT_CROP] {
            let val = Self::nbt_str(&event.entity.nbt, key).unwrap_or_default();
            tag.insert(key.into(), Tag::String(val.as_str().into()));
        }
        let growth = event
            .entity
            .data
            .get(DATA_GROWTH)
            .copied()
            .unwrap_or_else(|| Self::nbt_i32(&event.entity.nbt, NBT_GROWTH));
        let required = event
            .entity
            .data
            .get(DATA_REQUIRED)
            .copied()
            .unwrap_or_else(|| Self::nbt_i32(&event.entity.nbt, NBT_REQUIRED));
        let valid = match event.entity.nbt.get(&NBT_VALID.into()) {
            Some(Tag::Int(v)) => *v,
            _ => i32::from(required > 0),
        };
        tag.insert(NBT_GROWTH.into(), Tag::Int(growth));
        tag.insert(NBT_REQUIRED.into(), Tag::Int(required));
        tag.insert(NBT_VALID.into(), Tag::Int(valid));
        Some(tag)
    }

    fn block_entity_render_bounding_box(
        &self,
        _host: &dyn ClientHost,
        event: &mut BlockEntityRenderBoundingBoxEvent<'_>,
    ) {
        // Keep tall growing crops inside the pot frustum-visible.
        *event.bounds = [0.0, 0.0, 0.0, 1.0, 1.5, 1.0];
    }

    fn block_entity_submit(
        &self,
        host: &dyn ClientHost,
        event: &mut BlockEntitySubmitEvent<'_>,
    ) {
        let pot_type = Self::pot_type_for_block(event.block);
        let nbt = &event.entity.nbt;
        let soil_id = Self::nbt_str(nbt, NBT_SOIL);
        let crop_id = Self::nbt_str(nbt, NBT_CROP);
        let growth = Self::nbt_i32(nbt, NBT_GROWTH);
        let required = Self::nbt_i32(nbt, NBT_REQUIRED);
        let is_valid = match nbt.get(&NBT_VALID.into()) {
            Some(Tag::Int(v)) => *v != 0,
            _ => required > 0,
        };

        let progress = if pot_type.is_waxed() {
            1.0
        } else if required > 0 {
            (growth as f32 / required as f32).clamp(0.0, 1.0)
        } else {
            0.0
        };

        // 1. Render 3D soil strictly inside the inner hollow cavity [3..13, 1..7, 3..13]
        //    with slight anti-Z-fighting inset (matches `template/pot.json`).
        if let Some(sid) = soil_id.as_deref() {
            match resolve_soil_display(sid) {
                SoilDisplay::Fluid(fluid_id, tint) => {
                    if let Some(fkey) = host.fluid_key(fluid_id) {
                        let stack = FluidStack::new(fkey, 1000);
                        let mut opts = FluidBoxOptions::new(false, 0.0);
                        opts.argb = tint;
                        let _ = event.draw.fluid_box(
                            &stack,
                            [
                                SOIL_MIN_XZ,
                                SOIL_MIN_Y,
                                SOIL_MIN_XZ,
                                SOIL_MAX_XZ,
                                SOIL_MAX_Y,
                                SOIL_MAX_XZ,
                            ],
                            opts,
                        );
                    }
                }
                SoilDisplay::Block(bid) => {
                    let drawn_soil = if let Some(bkey) = host.block_key(bid) {
                        event.draw.push();
                        event.draw.translate([SOIL_MIN_XZ, SOIL_MIN_Y, SOIL_MIN_XZ]);
                        event.draw.scale([SOIL_SIZE_XZ, SOIL_SIZE_Y, SOIL_SIZE_XZ]);
                        let ok = event.draw.block(bkey, &[]);
                        event.draw.pop();
                        ok
                    } else {
                        false
                    };
                    if !drawn_soil
                        && let Some(ikey) = Self::lookup_item_key(host, bid)
                        && let Some(stack) = ItemStack::new(ikey, 1)
                    {
                        event.draw.push();
                        event
                            .draw
                            .translate([0.5, SOIL_MIN_Y + SOIL_SIZE_Y * 0.5, 0.5]);
                        event.draw.scale([SOIL_SIZE_XZ, SOIL_SIZE_Y, SOIL_SIZE_XZ]);
                        let _ = event
                            .draw
                            .item(&stack, ItemDisplayContext::Fixed, None, 0);
                        event.draw.pop();
                    }
                }
            }
        }

        // 2. Render 3D growing crop rising out of the soil, scaled by growth progress.
        if (is_valid || pot_type.is_waxed())
            && let Some(cid) = crop_id.as_deref()
        {
            let (block_name, max_age) = crop_block_display(cid);
            let scale = crop_render_scale_for(cid, progress);

            let drawn_block = if let Some(bkey) = host.block_key(&block_name) {
                event.draw.push();
                event
                    .draw
                    .translate([0.5 - scale * 0.5, SOIL_MAX_Y, 0.5 - scale * 0.5]);
                event.draw.scale([scale, scale, scale]);
                let ok = if let Some(max_a) = max_age {
                    let age = ((progress * f32::from(max_a)).floor() as u8).min(max_a);
                    let age_str = age.to_string();
                    event.draw.block(bkey, &[("age", age_str.as_str())])
                } else {
                    event.draw.block(bkey, &[])
                };
                event.draw.pop();
                ok
            } else {
                false
            };

            if !drawn_block
                && let Some(ikey) = Self::lookup_item_key(host, &block_name)
                && let Some(stack) = ItemStack::new(ikey, 1)
            {
                event.draw.push();
                event.draw.translate([0.5, SOIL_MAX_Y + scale * 0.45, 0.5]);
                event.draw.scale([scale, scale, scale]);
                let _ = event
                    .draw
                    .item(&stack, ItemDisplayContext::Fixed, None, 0);
                event.draw.pop();
            }
        }

        // Cache 3D geometry on GPU until soil, crop, valid flag, or visual stage changes.
        event.draw.keep();
    }

    fn screen(&self, _host: &dyn Host, event: &mut ScreenEvent<'_>) -> Option<Screen> {
        let pot_type = Self::pot_type_for_block(event.block);
        let is_hopper = pot_type.is_hopper();
        Some(Screen {
            width: 176.0,
            height: 166.0,
            slots: gui_slot_positions(is_hopper),
            inventory_y: 84.0,
            inventory_x: 8.0,
            own_labels: true,
            own_background: false,
            recipe_book: None,
            recipe_book_toggle: None,
        })
    }

    fn screen_draw(&self, _host: &dyn ClientHost, event: &mut ScreenDrawEvent<'_>) {
        let pot_type = Self::pot_type_for_block(event.block);
        let is_hopper = pot_type.is_hopper();
        let [ox, oy] = event.origin;
        let [bx, by, bw, bh] = Self::bar_rect(is_hopper);

        // Concise labels so long pot variant names never overlap the 4x3 hopper output grid.
        let title = match pot_type {
            PotType::Basic => "Botany Pot",
            PotType::Hopper => "Hopper Pot",
            PotType::Waxed => "Waxed Pot",
        };
        event
            .draw
            .text(title, [ox + 8.0, oy + 6.0], 0xFF40_4040, false);
        event
            .draw
            .text("Inventory", [ox + 8.0, oy + 72.0], 0xFF40_4040, false);

        // Progress bar backdrop
        event.draw.fill([ox + bx - 1.0, oy + by - 1.0, bw + 2.0, bh + 2.0], 0xFF37_3737);
        event.draw.fill([ox + bx, oy + by, bw, bh], 0xFF1E_1E1E);

        let growth = event.data.get(DATA_GROWTH).copied().unwrap_or(0);
        let required = event.data.get(DATA_REQUIRED).copied().unwrap_or(0);
        let (frac, color) = if pot_type.is_waxed() {
            (1.0, 0xFF64_B5F6) // ice blue: frozen display
        } else if required > 0 {
            let f = (growth as f32 / required as f32).clamp(0.0, 1.0);
            let c = if f >= 1.0 { 0xFFFF_D54F } else { 0xFF4C_AF50 };
            (f, c)
        } else {
            (0.0, 0xFF4C_AF50)
        };
        let fill_h = (bh * frac).round();
        if fill_h > 0.0 {
            event
                .draw
                .fill([ox + bx, oy + by + (bh - fill_h), bw, fill_h], color);
        }

        // Compact label under the pot slots
        let pct = (frac * 100.0).round() as i32;
        let label = if pot_type.is_waxed() {
            "WAX".to_owned()
        } else if required > 0 && growth >= required {
            "OK".to_owned()
        } else if required > 0 {
            format!("{pct}%")
        } else {
            "—".to_owned()
        };
        event
            .draw
            .text(&label, [ox + bx - 4.0, oy + by + bh + 3.0], 0xFF40_4040, false);
    }

    fn screen_tooltip(&self, _host: &dyn ClientHost, event: &mut ScreenTooltipEvent<'_>) {
        let pot_type = Self::pot_type_for_block(event.block);
        let [bx, by, bw, bh] = Self::bar_rect(pot_type.is_hopper());
        let [mx, my] = event.at;
        if mx < bx - 2.0 || mx > bx + bw + 2.0 || my < by - 2.0 || my > by + bh + 2.0 {
            return;
        }
        let growth = event.data.get(DATA_GROWTH).copied().unwrap_or(0);
        let required = event.data.get(DATA_REQUIRED).copied().unwrap_or(0);
        if pot_type.is_waxed() {
            event.lines.push("Waxed Botany Pot (growth frozen)".to_owned());
        } else if required <= 0 {
            event.lines.push("Insert soil & valid seed to grow".to_owned());
        } else if growth >= required {
            event.lines.push("Ready to harvest (100%)".to_owned());
        } else {
            let pct = ((growth as f32 / required as f32) * 100.0).clamp(0.0, 100.0);
            event
                .lines
                .push(format!("Growth: {pct:.0}% ({growth}/{required} ticks)"));
        }
    }

    fn can_place_item(&self, _event: &mut CanPlaceItemEvent<'_>) -> Option<bool> {
        // `ModContainer::inputs` is empty (hoppers cannot insert into pots), and `CanPlaceItemEvent`
        // receives no `Host` to resolve `ItemKey` IDs; slot filtering is enforced cleanly in
        // `menu_quick_move` and `block_entity_tick`.
        None
    }

    fn menu_quick_move(&self, host: &mut dyn ServerHost, event: &mut MenuQuickMoveEvent<'_>) -> Flow {
        let item_id = event.stack.item().id(host);
        if event.slot < event.container_slots {
            // Let vanilla move items from pot slots back to player inventory.
            return Flow::Continue;
        }
        Self::ensure_items(&mut event.entity.items);
        let cfg = current_config();
        let target_slot = if find_soil(&item_id).is_some() && event.entity.items[SOIL_SLOT].is_none() {
            Some(SOIL_SLOT)
        } else if resolve_crop_by_seed(&item_id, &cfg.custom_crops).is_some()
            && event.entity.items[SEED_SLOT].is_none()
        {
            Some(SEED_SLOT)
        } else if Self::is_harvest_tool(&item_id) && event.entity.items[TOOL_SLOT].is_none() {
            Some(TOOL_SLOT)
        } else {
            None
        };
        if let Some(slot_idx) = target_slot {
            // `ItemStack::count` is `NonZeroU32`, so `set_count(0)` fails silently and
            // returning `Flow::Cancel` would duplicate a single item. Only intercept stacks
            // with count > 1 (where decrementing succeeds) and let Horizon's own
            // `quickMoveStack` move a single item without duplication.
            if event.stack.count() <= 1 {
                return Flow::Continue;
            }
            let mut single = event.stack.clone();
            if single.set_count(1).is_ok()
                && event.stack.set_count(event.stack.count() - 1).is_ok()
            {
                event.entity.items[slot_idx] = Some(single);
                return Flow::Cancel;
            }
        }
        Flow::Continue
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let pos = event.pos;
        // `event.entity.id()` is the shared block-entity type (`botanypots:botany_pot`), NOT the
        // placed block ID — always resolve the real block at `pos` so Hopper and Waxed pots work.
        let pot_type = Self::resolve_pot_type_in_tick(host, pos, event.entity.id());
        let cfg = current_config();

        Self::ensure_items(&mut event.entity.items);
        Self::ensure_data(&mut event.entity.data);

        let soil_id = event.entity.items[SOIL_SLOT]
            .as_ref()
            .map(|s| s.item().id(host));
        let seed_id = event.entity.items[SEED_SLOT]
            .as_ref()
            .map(|s| s.item().id(host));
        let tool_ref = event.entity.items[TOOL_SLOT].as_ref();

        let soil_def = soil_id.as_deref().and_then(find_soil);
        let crop_def = seed_id
            .as_deref()
            .and_then(|id| resolve_crop_by_seed(id, &cfg.custom_crops));
        let valid_pair = match (soil_def, crop_def.as_ref()) {
            (Some(s), Some(c)) => c.accepts_soil(s.item_id),
            _ => false,
        };
        let eff_lvl = Self::tool_efficiency_level(host, tool_ref);
        let required = if valid_pair {
            required_growth_ticks(
                crop_def.as_ref().unwrap().grow_time(),
                soil_def.unwrap().growth_modifier,
                eff_lvl,
                0.0,
                &cfg,
            )
        } else {
            0
        };

        let mut state = Self::pot_state_from_data(pot_type, &event.entity.data);
        let before = event.entity.data.clone();
        let prev_stage = before.get(DATA_VISUAL_STAGE).copied().unwrap_or(0);
        let outcome = state.tick(
            soil_def.is_some(),
            valid_pair,
            required,
            cfg.hopper_export_interval_ticks,
        );

        if outcome.harvested
            && let (Some(soil), Some(crop)) = (soil_def, crop_def.as_ref())
        {
            let y = total_yield(1.0, 1.0, soil.yield_modifier, 0.0);
            let u = Self::next_unit_rng(pos, before[DATA_GROWTH]);
            let rolls = determine_roll_count(y, u);
            let drops = Self::collect_harvest_drops(crop, rolls, pos, before[DATA_GROWTH]);
            for (drop_id, drop_n) in drops {
                Self::insert_into_storage(host, &mut event.entity.items, &drop_id, drop_n);
            }
            Self::maybe_damage_tool(&mut event.entity.items[TOOL_SLOT], &cfg);
        }

        // Keep exact soil, crop block id, and validity flag in entity.nbt so
        // block_entity_update_tag syncs them cleanly to every client's 3D BlockEntityRenderer.
        let prev_soil = Self::nbt_str(&event.entity.nbt, NBT_SOIL);
        let prev_crop = Self::nbt_str(&event.entity.nbt, NBT_CROP);
        let prev_valid = Self::nbt_i32(&event.entity.nbt, NBT_VALID) != 0;
        let next_crop = crop_def
            .as_ref()
            .map(|c| c.display_block().to_owned())
            .or_else(|| {
                seed_id
                    .as_deref()
                    .map(|id| crop_block_display_id_from_seed(id).to_owned())
            });
        let render_ids_changed =
            prev_soil != soil_id || prev_crop != next_crop || prev_valid != valid_pair;
        if render_ids_changed {
            match soil_id.as_deref() {
                Some(s) => {
                    event.entity.nbt.insert(NBT_SOIL.into(), Tag::String(s.into()));
                }
                None => {
                    event.entity.nbt.remove(&NBT_SOIL.into());
                }
            }
            match next_crop.as_deref() {
                Some(c) => {
                    event.entity.nbt.insert(NBT_CROP.into(), Tag::String(c.into()));
                }
                None => {
                    event.entity.nbt.remove(&NBT_CROP.into());
                }
            }
            event
                .entity
                .nbt
                .insert(NBT_VALID.into(), Tag::Int(i32::from(valid_pair)));
        }

        let new_stage = visual_growth_stage(state.growth_time, required, pot_type.is_waxed());
        Self::write_pot_state(
            &mut event.entity.data,
            &state,
            required,
            new_stage,
            outcome.should_export,
        );
        let stage_changed = new_stage != prev_stage;
        if stage_changed || render_ids_changed || outcome.harvested {
            // Mirror growth & required into NBT on stage transitions so chunk-send update tags
            // and `/data get block` always carry exact crop age/progress.
            let growth_now = event.entity.data[DATA_GROWTH];
            event
                .entity
                .nbt
                .insert(NBT_GROWTH.into(), Tag::Int(growth_now));
            event
                .entity
                .nbt
                .insert(NBT_REQUIRED.into(), Tag::Int(required.max(0)));
            Self::write_open_waila_nbt(
                &mut event.entity.nbt,
                soil_id.as_deref(),
                next_crop.as_deref(),
                growth_now,
                required.max(0),
                valid_pair,
                pot_type.is_waxed(),
            );
        }
        *event.reply = if event.entity.data != before || outcome.harvested || render_ids_changed {
            if stage_changed || render_ids_changed {
                Self::sync_block_entity(host, pos);
            }
            BlockEntityTickReply::Changed
        } else {
            BlockEntityTickReply::Unchanged
        };
    }

    fn block_entity_tick_post(
        &self,
        host: &mut dyn ServerHost,
        event: &mut BlockEntityTickPostEvent<'_>,
    ) {
        let pot_type = Self::pot_type_for_block(event.block);
        if !pot_type.is_hopper() {
            return;
        }
        let Some(pos) = event.entity.position(host) else {
            return;
        };
        let data = event.entity.data_slots(host).unwrap_or_default();
        let export_ready = data.get(DATA_EXPORT_READY).copied().unwrap_or(0);
        if export_ready == 0 {
            return;
        }
        let Some(level) = event.entity.level(host) else {
            return;
        };
        let below = [pos[0], pos[1] - 1, pos[2]];
        let from = level.capability(host, &ITEMS, pos, Some(Direction::Down));
        let to = level.capability(host, &ITEMS, below, Some(Direction::Up));
        if let (Some(from_cap), Some(to_cap)) = (from, to) {
            let _ = host.transaction(|host, tx| {
                move_resources(host, &from_cap, &to_cap, |_| true, 64, tx)
            });
        }
    }
}
