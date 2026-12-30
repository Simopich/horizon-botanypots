//! Gameplay configuration mirroring `Gameplay.java` (Botany Pots 21.1.44),
//! extended with optional `[[custom_crops]]` definitions for modded saplings and crops.

use crate::catalog::{CropDrop, SAPLING_SOILS, expand_soil_categories};

/// Default config text written on first load.
pub const DEFAULT_CONFIG_TOML: &str = r#"# Botany Pots gameplay configuration (LGPL-2.1 port)
global_growth_modifier = 1.0
damage_harvest_tool = true
efficiency_growth_modifier = 0.05
hopper_export_interval_ticks = 20

# Optional custom modded crops/saplings (no recompile needed).
# Soil categories: "dirt", "sand", "nether", "soul", "water", "end", "sculk", "jungle", "stone", "snow"
# Explicit namespaced soil IDs (e.g. "minecraft:dirt") are also accepted.
# Drop format: "namespace:item" | "namespace:item:count" | "namespace:item:count:chance"
#
# [[custom_crops]]
# seed = "mymod:mystic_sapling"
# soil_categories = ["dirt"]
# growth_ticks = 480
# drops = ["mymod:mystic_acorn:1:1.0", "mymod:mystic_resin:1:0.5", "mymod:mystic_sapling:1:0.1", "minecraft:stick:1:0.5"]
# display_block = "mymod:mystic_sapling"
"#;

/// A custom modded crop or sapling loaded from `[[custom_crops]]` in the server config.
#[derive(Debug, Clone, PartialEq)]
pub struct CustomCropDef {
    pub seed: String,
    pub valid_soils: Vec<String>,
    pub growth_ticks: i32,
    pub drops: Vec<CropDrop>,
    pub display_block: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct GameplayConfig {
    pub global_growth_modifier: f32,
    pub damage_harvest_tool: bool,
    pub efficiency_growth_modifier: f32,
    pub hopper_export_interval_ticks: i32,
    pub custom_crops: Vec<CustomCropDef>,
}

impl Default for GameplayConfig {
    fn default() -> Self {
        Self {
            global_growth_modifier: 1.0,
            damage_harvest_tool: true,
            efficiency_growth_modifier: 0.05,
            hopper_export_interval_ticks: 20,
            custom_crops: Vec::new(),
        }
    }
}

/// Strip `# ...` comments while respecting quoted strings.
fn strip_comment(line: &str) -> &str {
    let mut in_double = false;
    let mut in_single = false;
    for (idx, ch) in line.char_indices() {
        match ch {
            '"' if !in_single => in_double = !in_double,
            '\'' if !in_double => in_single = !in_single,
            '#' if !in_double && !in_single => return &line[..idx],
            _ => {}
        }
    }
    line
}

fn unquote(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.len() >= 2
        && ((trimmed.starts_with('"') && trimmed.ends_with('"'))
            || (trimmed.starts_with('\'') && trimmed.ends_with('\'')))
    {
        trimmed[1..trimmed.len() - 1].trim().to_owned()
    } else {
        trimmed.to_owned()
    }
}

fn parse_string_array(raw: &str) -> Option<Vec<String>> {
    let trimmed = raw.trim();
    let inner = trimmed.strip_prefix('[')?.strip_suffix(']')?;
    let mut items = Vec::new();
    let mut cur = String::new();
    let mut in_double = false;
    let mut in_single = false;
    for ch in inner.chars() {
        match ch {
            '"' if !in_single => in_double = !in_double,
            '\'' if !in_double => in_single = !in_single,
            ',' if !in_double && !in_single => {
                let s = cur.trim();
                if !s.is_empty() {
                    items.push(unquote(s));
                }
                cur.clear();
            }
            _ => cur.push(ch),
        }
    }
    let s = cur.trim();
    if !s.is_empty() {
        items.push(unquote(s));
    }
    Some(items)
}

fn is_valid_namespaced_id(id: &str) -> bool {
    let Some((ns, path)) = id.split_once(':') else {
        return false;
    };
    !ns.is_empty()
        && !path.is_empty()
        && !path.contains(':')
        && !id.chars().any(char::is_whitespace)
}

/// Parse a drop string: `"namespace:item"`, `"namespace:item:count"`, or `"namespace:item:count:chance"`.
pub fn parse_drop_spec(raw: &str) -> Option<CropDrop> {
    let s = raw.trim();
    let parts: Vec<&str> = s.split(':').collect();
    if parts.len() < 2 || parts.len() > 4 {
        return None;
    }
    let item_id = format!("{}:{}", parts[0].trim(), parts[1].trim());
    if !is_valid_namespaced_id(&item_id) {
        return None;
    }
    let count = if parts.len() >= 3 {
        parts[2].trim().parse::<u32>().ok()?.clamp(1, 64)
    } else {
        1
    };
    let chance = if parts.len() == 4 {
        let c = parts[3].trim().parse::<f32>().ok()?;
        if !c.is_finite() {
            return None;
        }
        c.clamp(0.0, 1.0)
    } else {
        1.0
    };
    Some(CropDrop {
        item_id,
        count,
        chance,
    })
}

#[derive(Default)]
struct CustomCropBuilder {
    seed: Option<String>,
    soil_entries: Option<Vec<String>>,
    growth_ticks: i32,
    drops: Vec<CropDrop>,
    display_block: Option<String>,
}

impl CustomCropBuilder {
    fn new() -> Self {
        Self {
            growth_ticks: 1200,
            ..Self::default()
        }
    }

    fn finish(self) -> Option<CustomCropDef> {
        let seed = self.seed?;
        if !is_valid_namespaced_id(&seed) {
            return None;
        }
        let valid_soils = match self.soil_entries {
            Some(entries) => {
                let expanded = expand_soil_categories(&entries);
                if expanded.is_empty() {
                    return None;
                }
                expanded
            }
            None => SAPLING_SOILS.iter().map(|s| (*s).to_owned()).collect(),
        };
        let drops = if self.drops.is_empty() {
            vec![CropDrop {
                item_id: seed.clone(),
                count: 1,
                chance: 1.0,
            }]
        } else {
            self.drops
        };
        let display_block = self
            .display_block
            .filter(|id| is_valid_namespaced_id(id));
        Some(CustomCropDef {
            seed,
            valid_soils,
            growth_ticks: self.growth_ticks.clamp(20, 72_000),
            drops,
            display_block,
        })
    }
}

fn push_custom_crop(list: &mut Vec<CustomCropDef>, crop: CustomCropDef) {
    // Last definition for a given seed overrides earlier ones.
    if let Some(pos) = list.iter().position(|existing| existing.seed == crop.seed) {
        list[pos] = crop;
    } else {
        list.push(crop);
    }
}

impl GameplayConfig {
    /// Parse `key = value` and `[[custom_crops]]` TOML config defensively, clamping out-of-range values.
    pub fn parse(text: &str) -> Self {
        let mut cfg = Self::default();
        let mut active_crop: Option<CustomCropBuilder> = None;

        for raw_line in text.lines() {
            let line = strip_comment(raw_line).trim();
            if line.is_empty() {
                continue;
            }
            if line == "[[custom_crops]]" {
                if let Some(builder) = active_crop.take()
                    && let Some(crop) = builder.finish()
                {
                    push_custom_crop(&mut cfg.custom_crops, crop);
                }
                active_crop = Some(CustomCropBuilder::new());
                continue;
            }
            if line.starts_with('[') && line.ends_with(']') {
                if let Some(builder) = active_crop.take()
                    && let Some(crop) = builder.finish()
                {
                    push_custom_crop(&mut cfg.custom_crops, crop);
                }
                continue;
            }
            let Some((k, v)) = line.split_once('=') else {
                continue;
            };
            let key = k.trim();
            let val = v.trim();

            if let Some(builder) = active_crop.as_mut() {
                match key {
                    "seed" => {
                        builder.seed = Some(unquote(val));
                    }
                    "soil_categories" | "soils" => {
                        if let Some(arr) = parse_string_array(val) {
                            builder.soil_entries = Some(arr);
                        }
                    }
                    "growth_ticks" => {
                        if let Ok(t) = val.parse::<i32>() {
                            builder.growth_ticks = t.clamp(20, 72_000);
                        }
                    }
                    "drops" => {
                        if let Some(arr) = parse_string_array(val) {
                            builder.drops = arr
                                .iter()
                                .filter_map(|entry| parse_drop_spec(entry))
                                .collect();
                        }
                    }
                    "display_block" => {
                        let id = unquote(val);
                        if !id.is_empty() {
                            builder.display_block = Some(id);
                        }
                    }
                    _ => {}
                }
                continue;
            }

            match key {
                "global_growth_modifier" => {
                    if let Ok(x) = val.parse::<f32>()
                        && x.is_finite()
                    {
                        cfg.global_growth_modifier = x.clamp(0.01, 100.0);
                    }
                }
                "damage_harvest_tool" => {
                    if val.eq_ignore_ascii_case("true") {
                        cfg.damage_harvest_tool = true;
                    } else if val.eq_ignore_ascii_case("false") {
                        cfg.damage_harvest_tool = false;
                    }
                }
                "efficiency_growth_modifier" => {
                    if let Ok(x) = val.parse::<f32>()
                        && x.is_finite()
                    {
                        cfg.efficiency_growth_modifier = x.clamp(0.0, 10.0);
                    }
                }
                "hopper_export_interval_ticks" => {
                    if let Ok(x) = val.parse::<i32>() {
                        cfg.hopper_export_interval_ticks = x.clamp(1, 1200);
                    }
                }
                _ => {}
            }
        }

        if let Some(builder) = active_crop.take()
            && let Some(crop) = builder.finish()
        {
            push_custom_crop(&mut cfg.custom_crops, crop);
        }

        cfg
    }
}
