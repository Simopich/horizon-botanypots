//! Horizon runtime adapter (`BlockPart` + `BlockEntityPart`) for Botany Pots.
//!
//! Uses only pure `horizon-mod-api` calls:
//! - zero OS/FFI crates, zero `[[native.mixin]]`
//! - identical source compiles for Desktop (native & wasm32), Android, and static-linked iOS
//! - touch-friendly right-click interaction (no required keybinds!)

use std::sync::RwLock;

use mod_api::{
    AnalogOutputEvent, BlockEntityPart, BlockEntityTickEvent, BlockEntityTickReply,
    BlockEntityTicksEvent, BlockPart, GameMode, Hand, Host, Identifier, InteractionResult, ItemKey,
    ItemStack, LevelHost, PlayerRef, ServerHost, SoundSource, Text, UseItemOnEvent,
};

use crate::catalog::{
    POT_BLOCK_PATHS, crop_accepts_soil, find_crop_by_seed, find_interaction, find_soil,
};
use crate::config::GameplayConfig;
use crate::rules::{
    BONE_MEAL_MAX_TICKS, BONE_MEAL_MIN_TICKS, DEFAULT_BONEMEAL_COOLDOWN, PotState, PotType,
    SEED_SLOT, SLOT_COUNT, SOIL_SLOT, STORAGE_START, TOOL_SLOT, apply_fertilizer_growth,
    determine_roll_count, required_growth_ticks, total_yield,
};

/// Data-slot indices stored inside `ModBlockEntityFields::data`.
const DATA_GROWTH: usize = 0;
const DATA_REQUIRED: usize = 1;
const DATA_COMPARATOR: usize = 2;
const DATA_GROW_COOLDOWN: usize = 3;
const DATA_EXPORT_COOLDOWN: usize = 4;
const DATA_BONEMEAL_COOLDOWN: usize = 5;
const DATA_LEN: usize = 6;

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

    fn write_pot_state(data: &mut [i32], state: &PotState, required: i32) {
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
    }

    /// Lightweight deterministic pseudo-random unit float derived from position and tick state.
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
        // First merge into matching stacks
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
        // Then fill empty storage slots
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

    fn tool_efficiency_level(host: &dyn ServerHost, tool: Option<&ItemStack>) -> u32 {
        let Some(stack) = tool else {
            return 0;
        };
        // Check enchantment presence safely via NBT without assuming extra crates.
        let nbt = format!("{:?}", stack.to_nbt(host));
        let _ = host;
        if nbt.contains("minecraft:efficiency") {
            1
        } else {
            0
        }
    }

    fn status_line(
        host: &dyn ServerHost,
        pot_type: PotType,
        soil: Option<&str>,
        seed: Option<&str>,
        state: &PotState,
        required: i32,
    ) -> String {
        let _ = host;
        let kind = match pot_type {
            PotType::Basic => "Botany Pot",
            PotType::Hopper => "Hopper Botany Pot",
            PotType::Waxed => "Waxed Botany Pot",
        };
        if pot_type.is_waxed() {
            return format!(
                "{kind} [display frozen] — soil: {}, crop: {}",
                soil.unwrap_or("empty"),
                seed.unwrap_or("empty")
            );
        }
        let pct = if required > 0 {
            ((state.growth_time / required as f32) * 100.0).clamp(0.0, 100.0) as u32
        } else {
            0
        };
        let status = if required > 0 && state.growth_time >= required as f32 {
            "READY".to_owned()
        } else if soil.is_some() && seed.is_some() {
            format!("{pct}% ({}/{required}t)", state.growth_time as i32)
        } else {
            "idle".to_owned()
        };
        format!(
            "{kind} [{status}] — soil: {}, crop: {}",
            soil.unwrap_or("empty"),
            seed.unwrap_or("empty")
        )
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
}

#[mod_api::horizon_part]
impl BlockPart for BotanyPotPart {
    fn analog_output(&self, level: &dyn LevelHost, event: &mut AnalogOutputEvent) {
        let _ = level;
        let _ = event;
        // Comparator reads are updated via BE data slot DATA_COMPARATOR (0..=15).
    }

    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let player = host.player(event.click.player)?;
        let level = player.level(host)?;
        let pos = event.click.pos;
        let hand = event.click.hand;
        let is_creative = player.game_mode(host) == Some(GameMode::Creative);
        let be = host.block_entity(level, pos)?;
        let block_id = level.block(host, pos)?.id(host);
        let pot_type = Self::pot_type_for_block(&block_id);
        let cfg = current_config();

        let mut data = be.data_slots(host).unwrap_or_default();
        if data.len() < DATA_LEN {
            data.resize(DATA_LEN, 0);
        }
        let soil_stack = be.item_slot(host, SOIL_SLOT as u32).ok().flatten();
        let seed_stack = be.item_slot(host, SEED_SLOT as u32).ok().flatten();
        let tool_stack = be.item_slot(host, TOOL_SLOT as u32).ok().flatten();

        let soil_id = soil_stack.as_ref().map(|s| s.item().id(host));
        let seed_id = seed_stack.as_ref().map(|s| s.item().id(host));
        let held_stack = event.click.stack.cloned();
        let held_id = held_stack.as_ref().map(|s| s.item().id(host));

        let soil_def = soil_id.as_deref().and_then(find_soil);
        let crop_def = seed_id.as_deref().and_then(find_crop_by_seed);
        let valid_pair = match (soil_def, crop_def) {
            (Some(s), Some(c)) => crop_accepts_soil(c, s.item_id),
            _ => false,
        };
        let eff_lvl = Self::tool_efficiency_level(host, tool_stack.as_ref());
        let required = if valid_pair {
            required_growth_ticks(
                crop_def.unwrap().grow_time,
                soil_def.unwrap().growth_modifier,
                eff_lvl,
                0.0,
                &cfg,
            )
        } else {
            0
        };
        let mut state = Self::pot_state_from_data(pot_type, &data);

        let seal = host.transaction_open();
        let tx = host.transaction_current();

        // 1. Basic pot harvest by click when mature
        if pot_type == PotType::Basic
            && state.can_harvest(soil_def.is_some(), valid_pair, required)
        {
            let crop = crop_def.unwrap();
            let soil = soil_def.unwrap();
            let y = total_yield(1.0, 1.0, soil.yield_modifier, 0.0);
            let u = Self::next_unit_rng(pos, data[DATA_GROWTH]);
            let rolls = determine_roll_count(y, u);
            state.reset();
            Self::write_pot_state(&mut data, &state, required);
            host.transaction_close(&seal, true);
            let _ = be.set_data_slots(host, data);
            Self::spawn_drop(host, level, pos, crop.primary_drop, rolls);
            let at = [pos[0] as f64 + 0.5, pos[1] as f64 + 0.5, pos[2] as f64 + 0.5];
            level.play_sound(host, "minecraft:block.crop.break", at, SoundSource::Blocks, 0.8, 1.0);
            host.block_entity_sync(pos);
            return Some(InteractionResult::Success);
        }

        // 2. Bone meal fertilizer (400..=600 ticks, capped at required - 20)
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
                Self::write_pot_state(&mut data, &state, required);
                host.transaction_close(&seal, true);
                let _ = be.set_data_slots(host, data);
                if !is_creative
                    && let Some(hs) = held_stack
                {
                    Self::set_player_hand(host, player, hand, hs.shrink(1));
                }
                let at = [pos[0] as f64 + 0.5, pos[1] as f64 + 0.5, pos[2] as f64 + 0.5];
                level.play_sound(host, "minecraft:item.bone_meal.use", at, SoundSource::Blocks, 1.0, 1.0);
                host.block_entity_sync(pos);
                return Some(InteractionResult::Success);
            }
        }

        // 3. Pot interactions (shovel/hoe/water_bucket/lava_bucket)
        if !pot_type.is_waxed()
            && let (Some(hid), Some(sid)) = (held_id.as_deref(), soil_id.as_deref())
            && let Some(inter) = find_interaction(hid, sid)
            && let Some(new_soil_key) = Self::lookup_item_key(host, inter.new_soil)
            && let Some(new_soil_stack) = ItemStack::new(new_soil_key, 1)
            && let Some(tx_ref) = tx.as_ref()
        {
            let _ = be.set_item_slot(host, tx_ref, SOIL_SLOT as u32, Some(new_soil_stack));
            state.reset();
            Self::write_pot_state(&mut data, &state, 0);
            host.transaction_close(&seal, true);
            let _ = be.set_data_slots(host, data);
            if let Some(extra) = inter.extra_drop {
                Self::spawn_drop(host, level, pos, extra, 1);
            }
            let at = [pos[0] as f64 + 0.5, pos[1] as f64 + 0.5, pos[2] as f64 + 0.5];
            level.play_sound(host, "minecraft:item.hoe.till", at, SoundSource::Blocks, 0.9, 1.0);
            host.block_entity_sync(pos);
            return Some(InteractionResult::Success);
        }

        // 4. Insert valid soil into slot 0 if empty
        if !pot_type.is_waxed()
            && soil_id.is_none()
            && let Some(hid) = held_id.as_deref()
            && find_soil(hid).is_some()
            && let Some(hs) = held_stack.clone()
            && let Some(key) = Self::lookup_item_key(host, hid)
            && let Some(one) = ItemStack::new(key, 1)
            && let Some(tx_ref) = tx.as_ref()
        {
            let _ = be.set_item_slot(host, tx_ref, SOIL_SLOT as u32, Some(one));
            state.reset();
            Self::write_pot_state(&mut data, &state, 0);
            host.transaction_close(&seal, true);
            let _ = be.set_data_slots(host, data);
            if !is_creative {
                Self::set_player_hand(host, player, hand, hs.shrink(1));
            }
            let _ = player.tell(host, Text::literal(format!("Planted soil: {hid}")));
            host.block_entity_sync(pos);
            return Some(InteractionResult::Success);
        }

        // 5. Insert valid seed into slot 1 if soil is present and seed slot is empty
        if !pot_type.is_waxed()
            && seed_id.is_none()
            && let (Some(sdef), Some(hid)) = (soil_def, held_id.as_deref())
            && let Some(cdef) = find_crop_by_seed(hid)
            && crop_accepts_soil(cdef, sdef.item_id)
            && let Some(hs) = held_stack.clone()
            && let Some(key) = Self::lookup_item_key(host, hid)
            && let Some(one) = ItemStack::new(key, 1)
            && let Some(tx_ref) = tx.as_ref()
        {
            let _ = be.set_item_slot(host, tx_ref, SEED_SLOT as u32, Some(one));
            state.reset();
            let req = required_growth_ticks(cdef.grow_time, sdef.growth_modifier, eff_lvl, 0.0, &cfg);
            Self::write_pot_state(&mut data, &state, req);
            host.transaction_close(&seal, true);
            let _ = be.set_data_slots(host, data);
            if !is_creative {
                Self::set_player_hand(host, player, hand, hs.shrink(1));
            }
            let _ = player.tell(
                host,
                Text::literal(format!("Planted crop: {} ({req} ticks)", cdef.id)),
            );
            host.block_entity_sync(pos);
            return Some(InteractionResult::Success);
        }

        // 6. Touch-friendly status readout (empty hand or unrecognized item)
        host.transaction_close(&seal, false);
        let line = Self::status_line(
            host,
            pot_type,
            soil_id.as_deref(),
            seed_id.as_deref(),
            &state,
            required,
        );
        let _ = player.tell(host, Text::literal(line));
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

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let pos = event.pos;
        let pot_type = {
            let block_id = event.entity.id();
            Self::pot_type_for_block(block_id)
        };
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
        let crop_def = seed_id.as_deref().and_then(find_crop_by_seed);
        let valid_pair = match (soil_def, crop_def) {
            (Some(s), Some(c)) => crop_accepts_soil(c, s.item_id),
            _ => false,
        };
        let eff_lvl = Self::tool_efficiency_level(host, tool_ref);
        let required = if valid_pair {
            required_growth_ticks(
                crop_def.unwrap().grow_time,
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
        let outcome = state.tick(
            soil_def.is_some(),
            valid_pair,
            required,
            cfg.hopper_export_interval_ticks,
        );

        if outcome.harvested
            && let (Some(soil), Some(crop)) = (soil_def, crop_def)
        {
            let y = total_yield(1.0, 1.0, soil.yield_modifier, 0.0);
            let u = Self::next_unit_rng(pos, before[DATA_GROWTH]);
            let rolls = determine_roll_count(y, u);
            Self::insert_into_storage(host, &mut event.entity.items, crop.primary_drop, rolls);
        }

        Self::write_pot_state(&mut event.entity.data, &state, required);
        *event.reply = if event.entity.data != before || outcome.harvested {
            BlockEntityTickReply::Changed
        } else {
            BlockEntityTickReply::Unchanged
        };
    }
}


