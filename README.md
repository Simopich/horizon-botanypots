# Botany Pots for Horizon (`horizon-botanypots`)

Porting completo in **Rust** di **Botany Pots `21.1.44`** (`LGPL-2.1-only`) per [Horizon](https://playhorizon.dev), generato con il supporto di `horizon-porter` ([ModdedMCRust](https://github.com/Simopich/ModdedMCRust)) tramite decompilazione CFR condizionata alla licenza.

## Cosa include la **`v0.2.5`** (verificata live + screenshot reali 3D/GUI su Horizon `26.4.1`!)
- **183 varianti di vasi** (`61` materiali × `basic`, `hopper`, `waxed`) con asset originali LGPL-2.1, **183 definizioni item MC `26.4.1`**, **hitbox esatta** (`[2, 0, 2, 14, 8, 14]`), **244 ricette di crafting** e drop automatico di tutti i 15 slot alla rottura.
- **GUI completa a 15 slot (`ModContainer` + `Screen`):**
  - layout pixel-accurate da `BotanyPotMenu.java` (Basic/Waxed: terra `(80,48)`, seme `(80,22)`; Hopper: tool `(18,35)`, terra `(44,48)`, seme `(44,22)`, griglia 4×3 output `(80+col*18, 17+row*18)`);
  - **barra di crescita animata** (verde → oro quando `READY`, blu per `WAXED`) con **tooltip al passaggio** (`%`, `growth / required ticks`);
  - **shift-click (`menu_quick_move`)**.
- **Renderer 3D in-world senza Z-fighting (`block_entity_submit` + `block_entity_update_tag`):**
  - disegna il **vero blocco terreno 3D** dentro la cavità interna del vaso (`[3..13, 1..7, 3..13]` con leggero inset anti-Z-fighting) — e **`fluid_box` traslucido/luminoso** per `water_bucket`/secchi pesce e `lava_bucket` + fallback `draw.item`;
  - disegna la **vera coltura 3D che cresce progressivamente** (piante/sapling `0.40 → 0.72` come `BotanyPotRenderer.java`; blocchi pieni come melone/zucca/cactus `0.30 → 0.56`) con le **proprietà `age` reali** (es. il grano diventa dorato man mano che matura!);
  - **pulizia ghost automatica**: `block_entity_update_tag` invia sempre `bp_soil`/`bp_crop` (stringa vuota quando rimossi) + `bp_valid`, così rimuovere terra o seme aggiorna subito il vaso;
  - usa **`draw.keep()`** per cachare la geometria su GPU finché stato/stage non cambiano (ottimizzato per Desktop, Android Vulkan e iOS Metal).
- **Automazione Hopper reale:** auto-raccolta nei 12 slot interni (`3..15`) + **esportazione automatica verso contenitori/hopper sottostanti** via `ITEMS` capability (`block_entity_tick_post` con flag `DATA_EXPORT_READY` e `host.transaction`), usura tool (`damage_harvest_tool`) e lettura del livello reale di **`minecraft:efficiency`** da NBT.
- **Tutti i 51 terreni vanilla**, **82 colture** (**73 vanilla** + **tutti i 9 sapling/propaguli** integrati in stile Botany Trees per il loop Skyblock: `oak`, `spruce`, `birch`, `jungle`, `acacia`, `dark_oak`, `cherry`, `pale_oak`, `mangrove_propagule` con drop di tronchi, bastoncini, sapling, foglie e mele per oak/dark_oak), **6 interazioni tasto destro** con suoni originali.
- **Bone meal esatto** (`400..=600` tick, tetto `required - 20`, cooldown, **particelle `level_event(2011)`**, suono originale, gratis in Creative).
- **Configurazione server** (`config/botanypots-server.toml`) e **comparator `0..=15`**.
- **Compatibilità multipiattaforma:** `side = "both"`, solo `horizon-mod-api` puro, zero crate OS/FFI, zero `[[native.mixin]]`.

## Come provarla su Horizon
1. Scarica **`botanypots.hmod`** dalla [release privata `v0.2.5`](https://github.com/Simopich/horizon-botanypots/releases/tag/v0.2.5).
2. Sostituisci il file in `<istanza>/horizon-mods/botanypots.hmod`.
3. Assicurati che `<istanza>/horizon-mods.txt` contenga `mod.botanypots:true`.
4. In gioco:
   - piazza un vaso (es. `botanypots:terracotta_botany_pot` o `botanypots:terracotta_hopper_botany_pot`);
   - **tasto destro** apre la **GUI completa** (trascina o shift-click per terra, seme e tool);
   - vedrai subito **terra/acqua/lava e la pianta 3D crescere nel vaso**;
   - **bone meal** fa partire le particelle e accelera la crescita; sui vasi `basic` pronti, tasto destro raccoglie subito; sui vasi `hopper` sopra una chest gli item scendono da soli.

## Build & Verifica
```sh
cargo +1.99.1 test
cargo +1.99.1 clippy --all-targets -- -D warnings
cargo +1.99.1 horizon-mod check --uses
cargo +1.99.1 horizon-mod build --wasm
cargo +1.99.1 horizon-mod check target/horizon-mod/botanypots.hmod
```

## Licenza
Licenza **`LGPL-2.1-only`** come l'opera originale (vedi [LICENSE](LICENSE) e [NOTICE](NOTICE)).
