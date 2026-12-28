# Port: Botany Pots

- Original: Botany Pots (`botanypots`), `21.1.44`, NeoForge, MC `1.21.1`, https://github.com/Darkhax-Minecraft/BotanyPots
- Licence: `LGPL-2.1-only` (code and carried assets, see `LICENSE` and `NOTICE`) -> publishable under LGPL-2.1-only with corresponding source
- Horizon pin: `32847fd831fbc510add5a2596e3350a8df2d0790` (game `26.4.1`, Rust `1.99.1`)
- Shape: dual-target `horizon-mod-api` (builds as sandboxed `mod.wasm` and pure native Rust; zero OS/FFI crates, zero `[[native.mixin]]`)
- Platforms: Desktop (`full`, `side = "both"`), Android (`ARM64/Vulkan`, pure API, GPU-cached 3D rendering via `draw.keep()`), iOS (`ARM64/Metal`, best-effort static Rust without JIT)
- Scope of `v0.2.0`: Full Botany Pots core implementation — **183** pot variants with exact `[2,0,2,14,8,14]` hitbox and 183 MC 26.4.1 item model defs, **15-slot GUI screen** with pixel-matched `BotanyPotMenu.java` coordinates, live progress bar, tooltips, and shift-click, **3D in-world `BlockEntityRenderer`** (soil block / water & lava `fluid_box` + growing age-staged crop scaled by growth + GPU `keep()`), **Hopper auto-harvest & downward `ITEMS` export**, **51** vanilla soils, **73** vanilla crops (incl. fixed `melon_seeds`/`pumpkin_seeds`), **6** pot interactions, **bone meal particles (`level_event 2011`) & sounds**, **multi-drop harvest**, **tool efficiency level parsing & durability wear**, **comparator `0..=15`**, and **server config**.

## Behaviour

| ID | Behaviour | Evidence | Horizon home | Proof | Status |
|---|---|---|---|---|---|
| B1 | All 183 pot variants (`basic`, `hopper`, `waxed`) + hitbox `[2,0,2,14,8,14]` + 183 MC 26.4.1 item defs + 244 crafting recipes | `data:assets/botanypots/blockstates/`, `source:BotanyPotBlock.java` | `data` + `blocks` | `rule:catalog_matches_botany_pots_21_1_44_counts` | coded |
| B2 | Exact growth ticks formula + real NBT `minecraft:efficiency` level parsing | `source:Helpers.java` | `rules` + `pot` | `rule:growth_ticks_formula_matches_helpers_java`, `rule:renderer_gui_efficiency_and_drops_v02` | coded |
| B3 | Exact yield, probabilistic roll count & iconic multi-drop tables (`wheat`, `beetroots`, `melon`, `sweet_berry_bush`) | `source:Helpers.java` | `rules` + `pot` | `rule:yield_and_roll_count_edges`, `rule:renderer_gui_efficiency_and_drops_v02` | coded |
| B4 | Bone meal fertilizer (`400..=600`t, cap `required - 20`, cooldown, `level_event(2011)` particles, sound) | `source:BasicFertilizer.java` | `rules` + `use_item_on` | `rule:bonemeal_respects_range_margin_and_cooldown` | coded |
| B5 | Basic manual harvest, Hopper auto-harvest into 12 slots + downward `ITEMS` capability export (`block_entity_tick_post`), Waxed freeze, tool durability wear | `source:BotanyPotBlockEntity.java` | `rules` + `block_entity_tick` + `block_entity_tick_post` | `rule:basic_hopper_and_waxed_tick_cycles` | coded |
| B6 | All 51 vanilla soils, 73 vanilla crops (incl. `melon_seeds`/`pumpkin_seeds`), 6 pot interactions with exact sounds | `data:recipe/minecraft/` | `catalog` + `use_item_on` | `rule:crop_soil_and_interactions_match_recipes` | coded |
| B7 | Comparator output levels (`0..=15`) | `source:BotanyPotBlockEntity.java` | `rules` + `ModContainer` | `rule:comparator_bounds` | coded |
| B8 | Gameplay config (`global_growth_modifier`, `damage_harvest_tool`, `efficiency_growth_modifier`, `hopper_export_interval_ticks`) | `source:Gameplay.java` | `config` + hooks | `rule:config_and_state_roundtrip_clamp_safely` | coded |
| B9 | **15-slot GUI screen** matching `BotanyPotMenu.java` coordinates + progress bar (`green`/`gold`/`blue`) + hover tooltip + `can_place_item` + `menu_quick_move` | `source:BotanyPotMenu.java`, `source:BotanyPotScreen.java` | `ModContainer` + `screen`/`screen_draw`/`screen_tooltip` | `rule:renderer_gui_efficiency_and_drops_v02` | coded |
| B10 | **3D in-world `BlockEntityRenderer`** (soil block / water & lava `fluid_box` + age-scaled growing crop rising from soil + GPU `keep()` caching + expanded bounding box) | `source:AbstractDisplayRenderer.java` | `block_entity_submit` + `block_entity_update_tag` | `rule:renderer_gui_efficiency_and_drops_v02` | coded |
| B11 | Drop all 15 slots on block break & downward-only hopper extraction | `source:AbstractBotanyPotBlockEntity.java` | `ModContainer` (`faces`) | `cargo horizon-mod check` | coded |

## Remaining scope / upstream API notes

- Foreign-mod compatibility recipes (`biomeswevegone`, `undergarden`, etc.) and JEI integration require those mods to exist on Horizon.
- Waterlogging and dynamic `LEVEL` light state properties can be wired if `minecraft:terracotta` is paired with custom `state_properties`.
