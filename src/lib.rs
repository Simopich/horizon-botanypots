//! Faithful Rust/Horizon port of Botany Pots 21.1.44 (LGPL-2.1-only).
//!
//! Targets:
//! - Desktop (Windows / Linux / macOS): native or sandboxed `mod.wasm`
//! - Android (ARM64 / Vulkan): dual-target pure `horizon-mod-api`, zero OS/FFI, no mixins
//! - iOS (ARM64 / Metal, best-effort): static-linked pure Rust with no JIT

pub mod catalog;
pub mod config;
pub mod pot;
pub mod rules;
#[cfg(test)]
mod rules_tests;

use mod_api::{
    self, Block, BlocksEvent, Config, ConfigKind, ConfigLoadingEvent, ConfigReloadingEvent, Hooks,
    HostSide, RegisterConfigsEvent, Registrar, RegistrationContext,
};

use crate::catalog::POT_BLOCK_PATHS;
use crate::config::DEFAULT_CONFIG_TOML;
use crate::pot::{BotanyPotPart, apply_config_text};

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
    }

    fn blocks(&self, _cx: &RegistrationContext, event: &mut BlocksEvent<'_>) {
        for path in POT_BLOCK_PATHS {
            let mut block = Block::new(format!("botanypots:{path}"), "minecraft:terracotta");
            block.properties.hardness = Some(1.25);
            block.properties.explosion_resistance = Some(4.2);
            block.properties.occludes = Some(false);
            event.blocks.push(block);
        }
    }

    fn register_configs(&self, _host: HostSide, event: &mut RegisterConfigsEvent<'_>) {
        event
            .configs
            .push(Config::new("botanypots", ConfigKind::Server, DEFAULT_CONFIG_TOML));
    }

    fn config_loading(&self, _host: HostSide, event: &mut ConfigLoadingEvent<'_>) {
        if event.config.mod_id == "botanypots" {
            apply_config_text(&event.config.text);
        }
    }

    fn config_reloading(&self, _host: HostSide, event: &mut ConfigReloadingEvent<'_>) {
        if event.config.mod_id == "botanypots" {
            apply_config_text(&event.config.text);
        }
    }
}
