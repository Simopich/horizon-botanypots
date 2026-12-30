# Botany Pots for Horizon (`horizon-botanypots`)

A full, sandboxed **WebAssembly (`mod.wasm`)** Rust port of **[Botany Pots `21.1.44`](https://github.com/Darkhax-Minecraft/BotanyPots)** (`LGPL-2.1-only`) by Darkhax for [Horizon](https://playhorizon.dev) (Minecraft `26.4.1`).

Built on pure `horizon-mod-api` (no OS/FFI crates, no `[[native.mixin]]`) so the same crate targets **Desktop** (Windows / Linux / macOS), **Android** (ARM64 / Vulkan), and best-effort static **iOS** (ARM64 / Metal).

## Features (`v0.2.9`)

- **All 183 pot variants** (`61` materials × `basic`, `hopper`, `waxed`) with original `LGPL-2.1-only` assets, `183` Minecraft `26.4.1` item model definitions, exact hitbox (`[2, 0, 2, 14, 8, 14]`), `244` crafting recipes, and automatic container drops on break.
- **Full interactive GUI (`minecraft:generic_9x2` transport, 15 active slots + 3 hidden):**
  - Pixel-accurate slot layout matching `BotanyPotMenu.java` (Basic/Waxed: soil `(80, 48)`, seed `(80, 22)`; Hopper: tool `(18, 35)`, soil `(44, 48)`, seed `(44, 22)`, 4×3 output grid `(80 + col*18, 17 + row*18)`).
  - Clean non-overlapping labels (`Botany Pot` / `Hopper Pot` / `Waxed Pot` + `Inventory`).
  - Live vertical progress bar (green while growing, gold when ready, blue when waxed) with percentage readout and hover tooltip (`growth / required ticks`).
  - Opens on both empty-hand (`use_without_item`) and held-item (`use_item_on`) right-click; supports shift-click (`menu_quick_move`).
- **Z-fight-free 3D in-world renderer (`block_entity_submit` + `block_entity_update_tag`):**
  - Renders the real 3D soil block strictly inside the hollow cavity (`[3..13, 1..7, 3..13]` with anti-Z-fighting inset) — plus translucent/emissive `fluid_box` rendering for `water_bucket` (and fish buckets) and `lava_bucket`, with `draw.item` fallback.
  - Smoothly scales growing crops (`0.40 → 0.72` for plants/saplings matching `BotanyPotRenderer.java`; `0.30 → 0.56` for full-cube crops such as melon, pumpkin, and cactus) using real block `age` properties.
  - Clears removed soil/crop tags on update (`""` + `bp_valid`) to prevent ghost geometry, mirrors `bp_growth`/`bp_required` into NBT on stage transitions, and caches geometry on GPU with `draw.keep()`.
- **Real Hopper automation:** resolves each placed block's real `PotType` (`Basic` / `Hopper` / `Waxed`) in `block_entity_tick`, auto-harvests into internal storage slots `3..15`, and exports downward via the `ITEMS` capability (`block_entity_tick_post` with `DATA_EXPORT_READY` and `host.transaction`). Includes `damage_harvest_tool` durability wear and real NBT `minecraft:efficiency` level parsing.
- **51 vanilla soils & 92 crops:** all 73 vanilla Botany Pots `21.1.44` crops (including `melon_seeds`/`pumpkin_seeds` fixes and multi-drop tables), **all 9 vanilla saplings/propagules** (`oak`, `spruce`, `birch`, `jungle`, `acacia`, `dark_oak`, `cherry`, `pale_oak`, `mangrove_propagule`) dropping logs, sticks, saplings, leaves, and apples (oak/dark oak), **plus all 10 Sky Orchards resource saplings** (`dirt`, `petrified`, `clay`, `gravel`, `sand`, `coal`, `copper`, `iron`, `gold`, `diamond`) with SkyFactory 4-style `240–480` tick progression, acorns (1–2), resin (~50%), sapling (~10%), and sticks (~50%) using soft item lookup so Botany Pots works gracefully with or without Sky Orchards installed.
- **Extensible `[[custom_crops]]` server config:** add any modded sapling or crop in `config/botanypots_wasm-server.toml` without recompiling (`seed`, `soil_categories`/`soils`, `growth_ticks`, `drops` as `"item"`, `"item:count"`, or `"item:count:chance"`, and optional `display_block`).
- **6 right-click pot interactions** (shovel pathing, hoe tilling, water/lava transformations) with original sounds.
- **Exact bone meal behavior:** adds `400..=600` growth ticks (capped at `required - 20`), 5-tick cooldown, vanilla particles (`level_event(2011)`), sound, and free creative use.
- **Comparator output (`0..=15`) & server config** (`config/botanypots_wasm-server.toml`: `global_growth_modifier`, `damage_harvest_tool`, `efficiency_growth_modifier`, `hopper_export_interval_ticks`, and optional `[[custom_crops]]` entries).

## Installation

1. Download **`botanypots.hmod`** from the [Releases](https://github.com/Simopich/horizon-botanypots/releases) page.
2. Place it into `<horizon-instance>/horizon-mods/botanypots.hmod`.
3. Ensure `<horizon-instance>/horizon-mods.txt` contains `mod.botanypots:true`.

*(Note: This is an independent sandboxed WebAssembly port using the `botanypots:*` block namespace. Do not enable it simultaneously with another mod declaring the same `botanypots:*` blocks.)*

## Build & Verification

Pinned to Horizon SDK `32847fd831fbc510add5a2596e3350a8df2d0790` (Minecraft `26.4.1`, Rust `1.99.1`):

```sh
cargo +1.99.1 test
cargo +1.99.1 clippy --all-targets -- -D warnings
cargo +1.99.1 horizon-mod check --uses
cargo +1.99.1 horizon-mod build --wasm
cargo +1.99.1 horizon-mod check target/horizon-mod/botanypots.hmod
```

Verified with:
- Unit & `FakeHost` integration tests (`11/11` passing).
- Live `horizon-server` (`26.4.1`) world tests: zero mod/data warnings on boot, multi-cycle hopper auto-harvest & downward chest export, ghost NBT clearing, and waxed pot freeze.
- Real 1280×720 screenshots captured in `horizon-client` (overview, close-up wheat/fluids/cactus/sapling, top-down cavity Z-fighting check, and open `Hopper Pot` GUI).
- Asset scan: `0/65` PNG exact SHA-256 matches against Minecraft `26.4.1` textures.

## Credits & License

- Original mod: **[Botany Pots](https://github.com/Darkhax-Minecraft/BotanyPots)** (`v21.1.44`, Minecraft `1.21.1`) by **Darkhax** (`LGPL-2.1-only`).
- Corresponding source, original copyright notices, and disclosures ship in this repository ([LICENSE](LICENSE), [NOTICE](NOTICE), [PORT.md](PORT.md)).
- This port is licensed under **`LGPL-2.1-only`**. Not affiliated with or endorsed by Darkhax, Mojang Studios, or Microsoft.
