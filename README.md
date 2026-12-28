# Botany Pots for Horizon (`horizon-botanypots`)

Porting fedele in **Rust** di **Botany Pots `21.1.44`** (`LGPL-2.1-only`) per [Horizon](https://playhorizon.dev), generato con il supporto di `horizon-porter` ([ModdedMCRust](https://github.com/Simopich/ModdedMCRust)) usando la decompilazione CFR condizionata alla licenza.

## Cosa include (v0.1.0)
- **Tutte le 183 varianti di vasi** (61 materiali × `basic`, `hopper`, `waxed`) con asset originali LGPL-2.1 e tutte le **244 ricette di crafting**.
- **Tutti i 51 terreni vanilla** (inclusi `farmland` `+10%`, `sculk_catalyst` `+10%`, acqua, lava, neve, end stone, soul sand, ecc.).
- **Tutte le 73 colture vanilla** con vincoli esatti sui terreni e `grow_time` originali (es. `1200` tick base, `2400` sculk, `6000` catalyst/sensor/shrieker).
- **Tutte le 6 interazioni tasto destro** (`shovel` → `dirt_path`, `hoe` → `farmland`/`dirt` + `hanging_roots` da `rooted_dirt`, `water_bucket` + `lava_bucket` → `obsidian`/`stone`).
- **Bone meal** esatto (`400..=600` tick, tetto `required - 20`, cooldown, gratis in Creative).
- **Formule 1:1 da `Helpers.java` e `BotanyPotBlockEntity.java`:** crescita, resa, roll frazionari, comparator `0..=15`, `POST_HARVEST_GROW_COOLDOWN = 5`, vasi `Waxed` congelati, vasi `Hopper` con auto-raccolta in 12 slot interni (`3..15`).
- **Configurazione server** (`config/botanypots-server.toml`): `global_growth_modifier`, `damage_harvest_tool`, `efficiency_growth_modifier`, `hopper_export_interval_ticks`.

## Compatibilità multipiattaforma
- **Desktop (Windows / Linux / macOS):** `native` o `mod.wasm` sandboxed.
- **Android (ARM64 / Vulkan):** solo `horizon-mod-api` puro, zero crate OS/FFI, zero `[[native.mixin]]`, interazioni **touch-friendly** (nessun keybind obbligatorio).
- **iOS (ARM64 / Metal, best-effort):** stessa crate Rust pura compilabile staticamente senza JIT.

## Come provarla su Horizon

1. Scarica **`botanypots.hmod`** dalla release privata `v0.1.0` di questa repository (o da `target/horizon-mod/botanypots.hmod`).
2. **Su Desktop (Windows / Linux / macOS — `mod.wasm` sandboxed):** copia `botanypots.hmod` nella cartella `<istanza>/horizon-mods/`.
3. Aggiungi `mod.botanypots:true` in `<istanza>/horizon-mods.txt` (oppure abilita la mod dal launcher Horizon).
   *(Nota mobile: la crate usa solo `horizon-mod-api` puro senza FFI né `[[native.mixin]]`; per build source-native Android/iOS ARM64 si può aggiungere il blocco `[native]` pinnato alla build target.)*
4. In gioco (Survival o Creative):
   - piazza un vaso (es. `botanypots:terracotta_botany_pot` o `botanypots:terracotta_hopper_botany_pot`);
   - tasto destro con **terra** (es. `dirt` o `farmland`);
   - tasto destro con **semi** (es. `wheat_seeds`, `oak_sapling`, `carrot`);
   - tasto destro con **bone meal** per accelerare, oppure mano vuota per leggere lo stato (`%`, tick, terreno, coltura);
   - quando è `READY` su un vaso `basic`, tasto destro per raccogliere (il seme resta piantato!).

## Differenze note rispetto alla 21.1.44 Java
- L'interazione diretta tasto destro/status in chat sostituisce temporaneamente la GUI a 15 slot (comoda anche su touch Android/iOS).
- Il renderer 3D dinamico della pianta dentro il vaso non è ancora attivo (evita shader/render custom non portabili su mobile).
- L'esportazione automatica del vaso `Hopper` verso un contenitore sottostante e la proprietà `waterlogged`/`LEVEL` sono previste nelle prossime slice.
- Le compatibilità opzionali con mod esterne (JEI, BiomesWeveGone, Undergarden) non sono incluse in questa v0.1.0.

## Build & Verifica

```sh
cargo test
cargo clippy --all-targets -- -D warnings
cargo horizon-mod check --uses
cargo horizon-mod build --wasm
cargo horizon-mod check target/horizon-mod/botanypots.hmod
```

## Licenza
Licenza **`LGPL-2.1-only`** come l'opera originale (vedi [LICENSE](LICENSE) e [NOTICE](NOTICE)).
