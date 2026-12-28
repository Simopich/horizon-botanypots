//! Gameplay configuration mirroring `Gameplay.java` (Botany Pots 21.1.44).

/// Default config text written on first load.
pub const DEFAULT_CONFIG_TOML: &str = r#"# Botany Pots gameplay configuration (LGPL-2.1 port)
global_growth_modifier = 1.0
damage_harvest_tool = true
efficiency_growth_modifier = 0.05
hopper_export_interval_ticks = 20
"#;

#[derive(Debug, Clone, PartialEq)]
pub struct GameplayConfig {
    pub global_growth_modifier: f32,
    pub damage_harvest_tool: bool,
    pub efficiency_growth_modifier: f32,
    pub hopper_export_interval_ticks: i32,
}

impl Default for GameplayConfig {
    fn default() -> Self {
        Self {
            global_growth_modifier: 1.0,
            damage_harvest_tool: true,
            efficiency_growth_modifier: 0.05,
            hopper_export_interval_ticks: 20,
        }
    }
}

impl GameplayConfig {
    /// Parse `key = value` TOML-like config defensively, clamping out-of-range values.
    pub fn parse(text: &str) -> Self {
        let mut cfg = Self::default();
        for raw_line in text.lines() {
            let line = raw_line.split('#').next().unwrap_or("").trim();
            if line.is_empty() {
                continue;
            }
            let Some((k, v)) = line.split_once('=') else {
                continue;
            };
            let key = k.trim();
            let val = v.trim();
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
        cfg
    }
}
