# Port: Botany Pots

- Original: Botany Pots (`botanypots`), `21.1.44`, NeoForge, MC `1.21.1`, https://github.com/Darkhax-Minecraft/BotanyPots
- Licence: `LGPL-2.1-only` (code and carried assets, see `LICENSE` and `NOTICE`) -> publishable under LGPL-2.1-only with corresponding source
- Horizon pin: `32847fd831fbc510add5a2596e3350a8df2d0790` (game `26.4.1`, Rust `1.99.1`, mixins `4b21053b491513f3991272cca1898e39889de06c`)
- Shape: dual-target `horizon-mod-api` (builds as both `native` `.hmod` and sandboxed `mod.wasm`; zero OS/FFI crates, zero `[[native.mixin]]`)
- Platforms: Desktop (`full`), Android (`ARM64/Vulkan`, pure API & touch-friendly interactions), iOS (`ARM64/Metal`, best-effort static Rust without JIT)
- Scope of this version: All **183** pot variants (61 materials × basic, hopper, waxed), **51** vanilla soils, **73** vanilla crops, **6** pot interactions, bone meal fertilizer (`400..=600` ticks), **244** pot crafting recipes, exact `Helpers.java` growth/yield/roll formulas, comparator logic, and gameplay config.

## Behaviour

| ID | Behaviour | Evidence | Horizon home | Proof | Status |
|---|---|---|---|---|---|
| B1 | All 183 pot variants registered (`basic`, `hopper`, `waxed`) with carried assets & 244 crafting recipes | `data:assets/botanypots/blockstates/` | `data` + `wasm/native` | `rule:catalog_matches_botany_pots_21_1_44_counts` | coded |
| B2 | Exact growth ticks formula (`floor(crop / (global + soil + eff*level + pot))`) | `source:Helpers.java` | `rules` | `rule:growth_ticks_formula_matches_helpers_java` | coded |
| B3 | Exact yield & probabilistic roll count (`floor(y) + frac`) | `source:Helpers.java` | `rules` | `rule:yield_and_roll_count_edges` | coded |
| B4 | Bone meal fertilizer (`400..=600` ticks, capped at `required - 20`, cooldown) | `source:BasicFertilizer.java` | `rules` + `use_item_on` | `rule:bonemeal_respects_range_margin_and_cooldown` | coded |
| B5 | Basic manual harvest, Hopper auto-harvest into 12 storage slots + export timer, Waxed freeze | `source:BotanyPotBlockEntity.java` | `rules` + `block_entity_tick` | `rule:basic_hopper_and_waxed_tick_cycles` | coded |
| B6 | All 51 vanilla soils, 73 vanilla crops, 6 right-click pot interactions | `data:recipe/minecraft/` | `catalog` + `use_item_on` | `rule:crop_soil_and_interactions_match_recipes` | coded |
| B7 | Comparator output levels (`0..=15`) | `source:BotanyPotBlockEntity.java` | `rules` | `rule:comparator_bounds` | coded |
| B8 | Gameplay config (`global_growth_modifier`, `damage_harvest_tool`, `efficiency_growth_modifier`, `hopper_export_interval_ticks`) & safe state codec | `source:Gameplay.java` | `config` + hooks | `rule:config_and_state_roundtrip_clamp_safely` | coded |

## Known differences from upstream Java 21.1.44

- Touch-friendly right-click interaction replaces the custom 15-slot GUI screen so Android/iOS work out of the box without keyboard shortcuts.
- Custom 3D in-pot growing crop `BlockEntityRenderer` is not yet wired (avoids desktop-only rendering/shaders on mobile Vulkan/Metal).
- Hopper pot auto-harvest fills internal storage slots `3..15`; downward inventory transfer into chests/hoppers below awaits the next slice.
- Foreign-mod compatibility recipes (`biomeswevegone`, `undergarden`, etc.), JEI integration, and custom `CropOverride`/`SoilOverride` item components are deferred.
- `pot_type` uses `data` slot metadata on `botanypots:botany_pot`; waterlogging and dynamic `LEVEL` light require blockstate property wiring in a follow-up slice.
