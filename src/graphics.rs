use serde::{Deserialize, Serialize};

use crate::combat::{CombatState, DemonEye, SwordSchool};
use crate::data::GraphicsPreset;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Rgb {
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }

    pub const WHITE: Self = Self::new(255, 255, 255);
    pub const GOLD: Self = Self::new(255, 214, 92);
    pub const AZURE: Self = Self::new(40, 183, 255);
    pub const CRIMSON: Self = Self::new(255, 76, 76);
    pub const VIOLET: Self = Self::new(150, 110, 255);
    pub const EMERALD: Self = Self::new(72, 227, 136);

    pub fn from_hex(hex: &str) -> Self {
        let s = hex.trim().trim_start_matches('#');
        if s.len() != 6 {
            return Self::WHITE;
        }
        let r = u8::from_str_radix(&s[0..2], 16).unwrap_or(255);
        let g = u8::from_str_radix(&s[2..4], 16).unwrap_or(255);
        let b = u8::from_str_radix(&s[4..6], 16).unwrap_or(255);
        Self { r, g, b }
    }

    pub fn to_hex(self) -> String {
        format!("#{:02X}{:02X}{:02X}", self.r, self.g, self.b)
    }

    pub fn lerp(self, other: Self, t: f32) -> Self {
        let t = t.clamp(0.0, 1.0);
        let mix = |a: u8, b: u8| (a as f32 + (b as f32 - a as f32) * t).round() as u8;
        Self {
            r: mix(self.r, other.r),
            g: mix(self.g, other.g),
            b: mix(self.b, other.b),
        }
    }
}

/// Real-time post-processing and screen feedback state driven at 20 TPS.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScreenFxState {
    pub flash_rgb: Rgb,
    pub flash_alpha: f32,
    pub shake_intensity: f32,
    pub chromatic_aberration: f32,
    pub hitstop_ticks: u8,
    pub vignette_rgb: Rgb,
    pub vignette_alpha: f32,
    pub sky_tint_rgb: Rgb,
    pub sky_tint_alpha: f32,
    pub dynamic_light_rgb: Rgb,
    pub dynamic_light_radius: f32,
}

impl Default for ScreenFxState {
    fn default() -> Self {
        Self {
            flash_rgb: Rgb::WHITE,
            flash_alpha: 0.0,
            shake_intensity: 0.0,
            chromatic_aberration: 0.0,
            hitstop_ticks: 0,
            vignette_rgb: Rgb::WHITE,
            vignette_alpha: 0.0,
            sky_tint_rgb: Rgb::new(34, 48, 86),
            sky_tint_alpha: 0.0,
            dynamic_light_rgb: Rgb::AZURE,
            dynamic_light_radius: 0.0,
        }
    }
}

impl ScreenFxState {
    pub fn trigger_flash(&mut self, color: Rgb, alpha: f32, preset: &GraphicsPreset) {
        let scaled = (alpha * preset.screen_flash_strength).clamp(0.0, 0.95);
        if scaled >= self.flash_alpha {
            self.flash_rgb = color;
            self.flash_alpha = scaled;
        }
    }

    pub fn trigger_shake(&mut self, amount: f32, preset: &GraphicsPreset) {
        let scaled = (amount * preset.screen_shake_strength).clamp(0.0, 2.0);
        self.shake_intensity = self.shake_intensity.max(scaled);
    }

    pub fn trigger_hitstop(&mut self, ticks: u8, preset: &GraphicsPreset) {
        let scaled = (ticks as f32 * preset.hitstop_scale).round() as u8;
        self.hitstop_ticks = self.hitstop_ticks.max(scaled.min(8));
    }

    pub fn trigger_chromatic(&mut self, amount: f32, preset: &GraphicsPreset) {
        if preset.chromatic_aberration {
            self.chromatic_aberration = self.chromatic_aberration.max(amount.clamp(0.0, 1.0));
        }
    }

    pub fn pulse_dynamic_light(&mut self, color: Rgb, radius_mult: f32, preset: &GraphicsPreset) {
        self.dynamic_light_rgb = color;
        self.dynamic_light_radius =
            self.dynamic_light_radius
                .max((preset.dynamic_light_radius * radius_mult).clamp(0.0, 24.0));
    }

    pub fn on_thunder_storm(&mut self, preset: &GraphicsPreset) {
        self.trigger_flash(Rgb::new(210, 232, 255), 0.85, preset);
        self.trigger_shake(1.15, preset);
        self.trigger_chromatic(0.75, preset);
        self.sky_tint_rgb = Rgb::new(24, 30, 58);
        self.sky_tint_alpha = 0.65;
        self.pulse_dynamic_light(Rgb::new(150, 195, 255), 1.6, preset);
    }

    pub fn on_longsword_of_light(&mut self, preset: &GraphicsPreset) {
        self.trigger_flash(Rgb::new(255, 246, 200), 0.80, preset);
        self.trigger_shake(0.95, preset);
        self.trigger_chromatic(0.85, preset);
        self.trigger_hitstop(4, preset);
        self.pulse_dynamic_light(Rgb::GOLD, 1.5, preset);
    }

    pub fn on_perfect_parry(&mut self, preset: &GraphicsPreset) {
        self.trigger_flash(Rgb::new(170, 238, 255), 0.58, preset);
        self.trigger_shake(0.55, preset);
        self.trigger_chromatic(0.42, preset);
        self.trigger_hitstop(4, preset);
        self.pulse_dynamic_light(Rgb::AZURE, 1.15, preset);
    }

    pub fn on_overcast_cast(&mut self, color: Rgb, preset: &GraphicsPreset) {
        self.trigger_flash(color.lerp(Rgb::WHITE, 0.45), 0.55, preset);
        self.trigger_shake(0.65, preset);
        self.trigger_chromatic(0.50, preset);
        self.pulse_dynamic_light(color, 1.45, preset);
    }

    /// 20 TPS decay and persistent combat aura tinting — zero allocations.
    pub fn tick(&mut self, combat: &CombatState, preset: &GraphicsPreset) {
        self.flash_alpha = (self.flash_alpha * 0.72).max(0.0);
        if self.flash_alpha < 0.01 {
            self.flash_alpha = 0.0;
        }
        self.shake_intensity = (self.shake_intensity * 0.76).max(0.0);
        if self.shake_intensity < 0.01 {
            self.shake_intensity = 0.0;
        }
        self.chromatic_aberration = (self.chromatic_aberration * 0.74).max(0.0);
        if self.chromatic_aberration < 0.01 {
            self.chromatic_aberration = 0.0;
        }
        self.sky_tint_alpha = (self.sky_tint_alpha - 0.015).max(0.0);
        self.dynamic_light_radius = (self.dynamic_light_radius * 0.86).max(0.0);
        if self.dynamic_light_radius < 0.25 {
            self.dynamic_light_radius = 0.0;
        }
        self.hitstop_ticks = self.hitstop_ticks.saturating_sub(1);

        if !preset.vignette_enabled {
            self.vignette_alpha = 0.0;
            return;
        }

        // Priority: Demon Eye > Counter Window > Touki Aura
        if combat.demon_eye_active && combat.demon_eye != DemonEye::None {
            self.vignette_rgb = demon_eye_color(combat.demon_eye);
            self.vignette_alpha = 0.34;
        } else if combat.counter_ticks > 0 {
            self.vignette_rgb = Rgb::CRIMSON;
            self.vignette_alpha = 0.24;
        } else if combat.touki_active {
            self.vignette_rgb = school_accent_color(combat.school);
            self.vignette_alpha = 0.16;
        } else {
            self.vignette_alpha = (self.vignette_alpha - 0.04).max(0.0);
        }
    }
}

pub fn school_accent_color(school: SwordSchool) -> Rgb {
    match school {
        SwordSchool::SwordGod => Rgb::new(255, 206, 92),
        SwordSchool::WaterGod => Rgb::new(56, 198, 255),
        SwordSchool::NorthGod => Rgb::new(164, 114, 255),
        SwordSchool::None => Rgb::new(210, 224, 240),
    }
}

pub fn demon_eye_color(eye: DemonEye) -> Rgb {
    match eye {
        DemonEye::Foresight => Rgb::new(66, 232, 255),
        DemonEye::MagicPower => Rgb::new(255, 214, 88),
        DemonEye::XRay => Rgb::new(190, 128, 255),
        DemonEye::Void => Rgb::new(255, 70, 96),
        DemonEye::None => Rgb::WHITE,
    }
}

pub fn sword_rank_title(rank: u8) -> &'static str {
    match rank {
        0 => "Ученик",
        1 => "Средний",
        2 => "Продвинутый",
        3 => "Святой",
        4 => "Король",
        5 => "Император",
        _ => "Бог",
    }
}
