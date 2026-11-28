use std::fs;
use std::path::Path;

/// `config.goos` - same format and defaults as the original game:
/// `Key=Value` lines (exactly one '='), unknown keys ignored.
#[derive(Clone, Debug)]
pub struct Config {
    pub can_attack_at_random: bool,
    pub min_wandering_time: f32,
    pub max_wandering_time: f32,
    pub first_wander_time: f32,
}

impl Default for Config {
    fn default() -> Self {
        Config { can_attack_at_random: false, min_wandering_time: 20.0, max_wandering_time: 40.0, first_wander_time: 20.0 }
    }
}

impl Config {
    pub fn load(path: &Path) -> Config {
        let mut c = Config::default();
        let Ok(text) = fs::read_to_string(path) else { return c };
        for line in text.lines() {
            let parts: Vec<&str> = line.split('=').collect();
            if parts.len() != 2 { continue; }
            let (k, v) = (parts[0].trim(), parts[1].trim());
            match k {
                "CanAttackAtRandom" => if let Ok(b) = v.to_ascii_lowercase().parse::<bool>() { c.can_attack_at_random = b },
                "MinWanderingTimeSeconds" => if let Ok(x) = v.parse() { c.min_wandering_time = x },
                "MaxWanderingTimeSeconds" => if let Ok(x) = v.parse() { c.max_wandering_time = x },
                "FirstWanderTimeSeconds" => if let Ok(x) = v.parse() { c.first_wander_time = x },
                _ => {}
            }
        }
        c
    }
}
