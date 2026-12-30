//! Full Rust/Horizon port of Botany Pots 21.1.44 (LGPL-2.1-only).
//!
//! Includes:
//! - All 183 pot variants (`61` materials × `basic`, `hopper`, `waxed`) with exact hitbox shape
//! - Full 15-slot container GUI (`ModContainer` + `Screen` + progress bar + tooltips + shift-click)
//! - Full 3D in-world `BlockEntityRenderer` (`block_entity_submit` with soil/fluid/age-scaled crop + GPU `keep()`)
//! - Hopper auto-harvest & downward `ITEMS` capability export (`block_entity_tick_post`)
//! - All 51 vanilla soils, 92 crops (73 vanilla + 9 vanilla saplings/propagules + 10 Sky Orchards resource saplings), 6 pot interactions, bone meal particles/sounds, `[[custom_crops]]` config
//! - Pure `horizon-mod-api` (Desktop native/wasm + Android ARM64/Vulkan + best-effort iOS ARM64/Metal)

pub mod catalog;
pub mod config;
pub mod pot;
pub mod rules;
#[cfg(test)]
mod rules_tests;

use std::collections::BTreeMap;

use mod_api::{
    self, Block, BlockShapes, BlocksEvent, Config, ConfigKind, ConfigLoadingEvent,
    ConfigReloadingEvent, Hooks, HostSide, ModContainer, RegisterConfigsEvent, Registrar,
    RegistrationContext,
};

use crate::catalog::POT_BLOCK_PATHS;
use crate::config::DEFAULT_CONFIG_TOML;
use crate::pot::{BotanyPotPart, apply_config_text};
use crate::rules::{PotType, SLOT_COUNT, STORAGE_START};

/// Exact `BotanyPotBlock.SHAPE` = `Block.box(2, 0, 2, 14, 8, 14)` in block units.
const POT_HITBOX: [f64; 6] = [0.125, 0.0, 0.125, 0.875, 0.5, 0.875];

#[derive(Default)]
pub struct BotanyPots;

#[mod_api::horizon_mod]
impl Hooks for BotanyPots {
    fn register(&self, r: &mut dyn Registrar, _cx: &RegistrationContext) {
        let block_ids: Vec<String> = POT_BLOCK_PATHS
            .iter()
            .map(|p| format!("botanypots:{p}"))
            .collect();
        let block_refs: Vec<&str> = block_ids.iter().map(String::as_str).collect();

        let be_type = r
            .block_entity_type("botany_pot")
            .blocks(&block_refs)
            .build();
        let _ = r.block_entity_part(&be_type, BotanyPotPart);

        // Register container matching `minecraft:generic_9x2` (18 slots; slots 15..18 stay hidden
        // via `Screen.slots = None` while slots 0..15 match `BotanyPotMenu.java` pixel-for-pixel).
        let output_slots: Vec<usize> = (STORAGE_START..SLOT_COUNT).collect();
        for (path, full_id) in POT_BLOCK_PATHS.iter().zip(block_ids.iter()) {
            let pot_type = PotType::from_block_path(path).unwrap_or(PotType::Basic);
            let down_slots = if pot_type.is_hopper() {
                output_slots.clone()
            } else {
                Vec::new()
            };
            let container = ModContainer {
                slots: 18,
                // Direction order: [Down, Up, North, South, West, East]
                faces: [down_slots, Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new()],
                inputs: Vec::new(),
                outputs: if pot_type.is_hopper() {
                    output_slots.clone()
                } else {
                    Vec::new()
                },
                menu: Some("minecraft:generic_9x2".to_owned()),
            };
            let key = r.block_key(full_id);
            r.block_container(&key, container);
        }
    }

    fn blocks(&self, _cx: &RegistrationContext, event: &mut BlocksEvent<'_>) {
        let shape = BlockShapes {
            properties: Vec::new(),
            values: BTreeMap::new(),
            default: Some(vec![POT_HITBOX]),
        };
        for path in POT_BLOCK_PATHS {
            let mut block = Block::new(format!("botanypots:{path}"), "minecraft:terracotta");
            block.properties.hardness = Some(1.25);
            block.properties.explosion_resistance = Some(4.2);
            block.properties.occludes = Some(false);
            block.shapes = Some(shape.clone());
            block.collision_shapes = Some(shape.clone());
            event.blocks.push(block);
        }
    }

    fn register_configs(&self, _host: HostSide, event: &mut RegisterConfigsEvent<'_>) {
        event.configs.push(Config::new(
            "botanypots_wasm",
            ConfigKind::Server,
            DEFAULT_CONFIG_TOML,
        ));
    }

    fn config_loading(&self, _host: HostSide, event: &mut ConfigLoadingEvent<'_>) {
        if event.config.mod_id == "botanypots_wasm" {
            apply_config_text(&event.config.text);
        }
    }

    fn config_reloading(&self, _host: HostSide, event: &mut ConfigReloadingEvent<'_>) {
        if event.config.mod_id == "botanypots_wasm" {
            apply_config_text(&event.config.text);
        }
    }
}
