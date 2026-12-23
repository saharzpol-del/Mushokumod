use serde::{Deserialize, Serialize};

use crate::combat::{CombatState, DemonEye};
use crate::data::{SpellDef, StaffDef};

pub const MAX_STAFF_UPGRADE: u8 = 5;
pub const OVERCAST_THRESHOLD: f32 = 0.80;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StaffState {
    pub equipped_id: Option<String>,
    pub upgrade_level: u8,
    pub charge: f32,
    pub channeling: bool,
    pub charges_ready: u8,
    pub glow_pulse: f32,
}

impl Default for StaffState {
    fn default() -> Self {
        Self {
            equipped_id: Some("wooden_training_staff".into()),
            upgrade_level: 0,
            charge: 0.0,
            channeling: false,
            charges_ready: 3,
            glow_pulse: 0.0,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct EffectiveSpellCast {
    pub damage: f32,
    pub mp_cost: f32,
    pub cast_sec: f32,
    pub cooldown_sec: f32,
    pub crit_chance: f32,
    pub affinity_matched: bool,
    pub overcast: bool,
    pub circle_scale: f32,
    pub glow_intensity: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UpgradeCost {
    pub coins: u32,
    pub mana_crystals: u8,
    pub star_cores: u8,
}

impl StaffState {
    pub fn equip(&mut self, staff: &StaffDef, upgrade_level: u8) {
        self.equipped_id = Some(staff.id.clone());
        self.upgrade_level = upgrade_level.min(MAX_STAFF_UPGRADE);
        self.charge = 0.0;
        self.channeling = false;
        self.charges_ready = staff.max_charges;
        self.glow_pulse = 0.4;
    }

    pub fn unequip(&mut self) {
        self.equipped_id = None;
        self.upgrade_level = 0;
        self.charge = 0.0;
        self.channeling = false;
        self.charges_ready = 0;
        self.glow_pulse = 0.0;
    }

    pub fn is_overcast_ready(&self) -> bool {
        self.charge >= OVERCAST_THRESHOLD
    }

    pub fn begin_channel(&mut self) {
        if self.equipped_id.is_some() {
            self.channeling = true;
        }
    }

    pub fn stop_channel(&mut self) {
        self.channeling = false;
    }

    /// 20 TPS update — zero heap allocations.
    pub fn tick(&mut self, staff: Option<&StaffDef>) {
        let Some(staff) = staff else {
            self.channeling = false;
            self.charge = 0.0;
            self.glow_pulse = 0.0;
            return;
        };

        let upgrade_speed = 1.0 + self.upgrade_level as f32 * 0.08;
        if self.channeling {
            let delta = (staff.charge_per_sec * upgrade_speed) / 20.0;
            self.charge = (self.charge + delta).min(1.0);
            self.glow_pulse = (self.glow_pulse + 0.14).min(1.0);
        } else {
            self.charge = (self.charge - 0.55 / 20.0).max(0.0);
            let idle_floor = 0.15 + self.upgrade_level as f32 * 0.05;
            self.glow_pulse = (self.glow_pulse - 0.03).max(idle_floor.min(0.45));
        }
    }

    /// Consumes charge on cast and returns whether the cast triggered Overcast.
    pub fn consume_on_cast(&mut self, staff: Option<&StaffDef>) -> bool {
        let Some(staff) = staff else {
            return false;
        };
        let overcast = self.is_overcast_ready();
        self.channeling = false;
        self.charge = 0.0;
        self.glow_pulse = if overcast { 1.0 } else { 0.72 };
        if self.charges_ready > 0 {
            self.charges_ready -= 1;
        } else {
            self.charges_ready = staff.max_charges.saturating_sub(1);
        }
        overcast
    }

    /// Refills stored staff charges (for example, at rest or via mana elixir).
    pub fn refill_charges(&mut self, staff: &StaffDef) {
        self.charges_ready = staff.max_charges;
    }

    pub fn try_upgrade(&mut self) -> Result<u8, &'static str> {
        if self.equipped_id.is_none() {
            return Err("Сначала экипируй посох.");
        }
        if self.upgrade_level >= MAX_STAFF_UPGRADE {
            return Err("Посох уже пробуждён до максимума (+5).");
        }
        self.upgrade_level += 1;
        self.glow_pulse = 1.0;
        Ok(self.upgrade_level)
    }
}

pub fn upgrade_cost(current_level: u8) -> Option<UpgradeCost> {
    match current_level {
        0 => Some(UpgradeCost {
            coins: 120,
            mana_crystals: 2,
            star_cores: 0,
        }),
        1 => Some(UpgradeCost {
            coins: 240,
            mana_crystals: 4,
            star_cores: 0,
        }),
        2 => Some(UpgradeCost {
            coins: 420,
            mana_crystals: 6,
            star_cores: 1,
        }),
        3 => Some(UpgradeCost {
            coins: 700,
            mana_crystals: 10,
            star_cores: 1,
        }),
        4 => Some(UpgradeCost {
            coins: 1100,
            mana_crystals: 14,
            star_cores: 2,
        }),
        _ => None,
    }
}

/// Checks if a staff has elemental synergy with a spell school.
pub fn has_element_affinity(staff: &StaffDef, spell_school: &str) -> bool {
    match staff.element.as_str() {
        "none" => false,
        "summon" => matches!(spell_school, "summon" | "barrier"),
        "heal" => matches!(spell_school, "heal" | "barrier"),
        "thunder" => matches!(spell_school, "thunder" | "water"),
        elem => elem == spell_school,
    }
}

/// Computes final spell parameters using the equipped staff, awakening level, overcast, and combat state.
pub fn effective_spell_stats(
    spell: &SpellDef,
    staff: Option<&StaffDef>,
    upgrade_level: u8,
    overcast: bool,
    combat: &CombatState,
) -> EffectiveSpellCast {
    let mut power = 1.0f32;
    let mut mp_mult = 1.0f32;
    let mut cast_speed = 1.0f32;
    let mut cd_mult = 1.0f32;
    let mut crit = 0.05f32;
    let mut affinity_matched = false;
    let mut glow = 0.50f32 + spell.tier as f32 * 0.12;
    let mut circle_scale = 1.0f32 + spell.tier as f32 * 0.22;

    if let Some(st) = staff {
        let lvl = upgrade_level.min(MAX_STAFF_UPGRADE) as f32;
        power *= st.spell_power_mult + lvl * 0.06;
        mp_mult *= (st.mp_cost_mult - lvl * 0.015).max(0.50);
        cast_speed *= st.cast_speed_mult + lvl * 0.05;
        cd_mult *= (st.cooldown_mult - lvl * 0.02).max(0.48);
        crit = (st.crit_chance + lvl * 0.015).min(0.65);
        glow = st.glow_intensity + lvl * 0.08 + spell.tier as f32 * 0.08;
        circle_scale += lvl * 0.06;

        if has_element_affinity(st, &spell.school) {
            affinity_matched = true;
            power *= 1.18;
            mp_mult *= 0.88;
            cast_speed *= 1.10;
            glow += 0.22;
            circle_scale += 0.15;
        }
    }

    if combat.touki_active {
        power *= 1.12;
        glow += 0.12;
    }

    if combat.demon_eye_active && combat.demon_eye == DemonEye::MagicPower {
        power *= 1.15;
        crit = (crit + 0.08).min(0.75);
        glow += 0.18;
    }

    if overcast {
        power *= 1.42;
        crit = (crit + 0.12).min(0.85);
        circle_scale *= 1.38;
        glow += 0.40;
    }

    EffectiveSpellCast {
        damage: (spell.dmg as f32 * power * 10.0).round() / 10.0,
        mp_cost: (spell.mp as f32 * mp_mult).max(1.0).round(),
        cast_sec: ((spell.cast_sec / cast_speed) * 100.0).round() / 100.0,
        cooldown_sec: ((spell.cd * cd_mult) * 100.0).round() / 100.0,
        crit_chance: (crit * 100.0).round() / 100.0,
        affinity_matched,
        overcast,
        circle_scale: (circle_scale * 100.0).round() / 100.0,
        glow_intensity: glow.clamp(0.25, 2.2),
    }
}
