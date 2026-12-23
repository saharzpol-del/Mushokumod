use std::collections::VecDeque;

use serde::{Deserialize, Serialize};

use crate::combat::{CombatState, SwordSchool};
use crate::data::{GraphicsPreset, SchoolPalette, SpellDef, StaffDef, SwordDef};
use crate::graphics::{Rgb, ScreenFxState, school_accent_color};

pub const DEFAULT_VFX_QUEUE_CAP: usize = 64;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MagicCircleVfx {
    pub school: String,
    pub layers: u8,
    pub radius: f32,
    pub segments: u16,
    pub rune_count: u8,
    pub rotation_speed: f32,
    pub primary_rgb: Rgb,
    pub secondary_rgb: Rgb,
    pub core_rgb: Rgb,
    pub glow_intensity: f32,
    pub elevation: f32,
    pub duration_ticks: u16,
    pub counter_rotate: bool,
    pub texture_key: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SlashArcVfx {
    pub school: SwordSchool,
    pub combo_step: u8,
    pub angle_deg: f32,
    pub sweep_deg: f32,
    pub radius: f32,
    pub thickness: f32,
    pub segments: u16,
    pub primary_rgb: Rgb,
    pub core_rgb: Rgb,
    pub afterimages: u8,
    pub sparks: u16,
    pub hitstop_ticks: u8,
    pub shake: f32,
    pub is_finisher: bool,
    pub is_counter: bool,
    pub texture_key: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LightningBoltVfx {
    pub segments: u16,
    pub forks: u8,
    pub thickness: f32,
    pub core_rgb: Rgb,
    pub glow_rgb: Rgb,
    pub ground_ring_radius: f32,
    pub duration_ticks: u16,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum VfxEvent {
    CastCircle(MagicCircleVfx),
    ProjectileTrail {
        school: String,
        particle_kind: String,
        primary_rgb: Rgb,
        secondary_rgb: Rgb,
        count: u16,
        helix_turns: f32,
        speed: f32,
    },
    SpellImpact {
        school: String,
        kind: String,
        primary_rgb: Rgb,
        core_rgb: Rgb,
        radius: f32,
        particles: u16,
        shockwave_rings: u8,
        duration_ticks: u16,
    },
    LightningStorm(LightningBoltVfx),
    HealingHelix {
        primary_rgb: Rgb,
        secondary_rgb: Rgb,
        radius: f32,
        height: f32,
        particles: u16,
        duration_ticks: u16,
    },
    BarrierDome {
        primary_rgb: Rgb,
        secondary_rgb: Rgb,
        radius: f32,
        hex_density: u8,
        duration_ticks: u16,
    },
    SummonPortal {
        circle: MagicCircleVfx,
        pillar_height: f32,
        particles: u16,
    },
    WindVortex {
        primary_rgb: Rgb,
        secondary_rgb: Rgb,
        radius: f32,
        ribbons: u8,
        particles: u16,
        duration_ticks: u16,
    },
    SwordSlash(SlashArcVfx),
    PerfectParryBurst {
        primary_rgb: Rgb,
        core_rgb: Rgb,
        ring_radius: f32,
        sparks: u16,
        hitstop_ticks: u8,
    },
    LongswordDash {
        beam_length: f32,
        afterimages: u8,
        primary_rgb: Rgb,
        core_rgb: Rgb,
        sonic_rings: u8,
    },
    WaterCounterWave {
        radius: f32,
        ribbons: u8,
        primary_rgb: Rgb,
        core_rgb: Rgb,
        sparks: u16,
    },
    ShadowDecoy {
        afterimages: u8,
        smoke_particles: u16,
        primary_rgb: Rgb,
        blind_ring_radius: f32,
    },
    ToukiPulse {
        school: SwordSchool,
        primary_rgb: Rgb,
        particles: u16,
        intensity: f32,
    },
    StaffChargeGlow {
        orb_rgb: Rgb,
        beam_rgb: Rgb,
        charge_ratio: f32,
        overcast_ready: bool,
        particles: u16,
    },
    StaffOvercastNova {
        orb_rgb: Rgb,
        beam_rgb: Rgb,
        radius: f32,
        particles: u16,
    },
}

/// Bounded queue of VFX events so client rendering never accumulates unbounded memory.
#[derive(Debug, Clone)]
pub struct VfxQueue {
    cap: usize,
    events: VecDeque<VfxEvent>,
}

impl Default for VfxQueue {
    fn default() -> Self {
        Self::with_capacity(DEFAULT_VFX_QUEUE_CAP)
    }
}

impl VfxQueue {
    pub fn with_capacity(cap: usize) -> Self {
        let cap = cap.max(1);
        Self {
            cap,
            events: VecDeque::with_capacity(cap),
        }
    }

    pub fn push(&mut self, ev: VfxEvent) {
        if self.events.len() >= self.cap {
            self.events.pop_front();
        }
        self.events.push_back(ev);
    }

    pub fn extend<I: IntoIterator<Item = VfxEvent>>(&mut self, iter: I) {
        for ev in iter {
            self.push(ev);
        }
    }

    pub fn drain_all(&mut self) -> Vec<VfxEvent> {
        self.events.drain(..).collect()
    }

    pub fn len(&self) -> usize {
        self.events.len()
    }

    pub fn is_empty(&self) -> bool {
        self.events.is_empty()
    }
}

fn find_palette<'a>(palettes: &'a [SchoolPalette], school: &str) -> Option<&'a SchoolPalette> {
    palettes.iter().find(|p| p.school == school)
}

fn scale_particles(base: u16, preset: &GraphicsPreset, boost: f32) -> u16 {
    let val = (base as f32 * boost).round() as u16;
    val.clamp(4, preset.max_particles_per_event)
}

/// Generates layered anime spell VFX (magic circle + trail + signature school effect) and triggers screen FX.
#[allow(clippy::too_many_arguments)]
pub fn emit_spell_vfx(
    spell: &SpellDef,
    staff: Option<&StaffDef>,
    overcast: bool,
    palettes: &[SchoolPalette],
    preset: &GraphicsPreset,
    queue: &mut VfxQueue,
    screen_fx: &mut ScreenFxState,
) {
    let pal = find_palette(palettes, &spell.school);
    let mut primary = pal.map(|p| Rgb::from_hex(&p.primary)).unwrap_or(Rgb::AZURE);
    let mut secondary = pal.map(|p| Rgb::from_hex(&p.secondary)).unwrap_or(Rgb::GOLD);
    let core = pal.map(|p| Rgb::from_hex(&p.core)).unwrap_or(Rgb::WHITE);
    let circle_tex = pal
        .map(|p| p.circle_texture.clone())
        .unwrap_or_else(|| "mushoku_tensei_rust:vfx/circle_water".into());
    let particle_kind = pal
        .map(|p| p.particle_kind.clone())
        .unwrap_or_else(|| "arcane_spark".into());

    let mut glow = 0.70 + spell.tier as f32 * 0.14;
    let mut boost = 1.0 + spell.tier as f32 * 0.15;

    if let Some(st) = staff {
        let orb = Rgb::from_hex(&st.orb_color);
        let beam = Rgb::from_hex(&st.beam_color);
        primary = primary.lerp(orb, 0.25);
        secondary = secondary.lerp(beam, 0.25);
        glow = glow.max(st.glow_intensity);
        boost *= 1.0 + st.tier as f32 * 0.08;
    }

    if overcast {
        glow *= 1.35;
        boost *= 1.45;
        screen_fx.on_overcast_cast(primary, preset);
        queue.push(VfxEvent::StaffOvercastNova {
            orb_rgb: primary,
            beam_rgb: secondary,
            radius: 2.2 + spell.tier as f32 * 0.45,
            particles: scale_particles(28, preset, boost),
        });
    } else {
        screen_fx.pulse_dynamic_light(primary, 0.8 + spell.tier as f32 * 0.12, preset);
    }

    let layers = match spell.tier {
        0..=1 => 1,
        2..=3 => 2,
        _ => 3,
    } + u8::from(overcast);

    let circle = MagicCircleVfx {
        school: spell.school.clone(),
        layers: layers.min(4),
        radius: (1.25 + spell.tier as f32 * 0.35) * if overcast { 1.35 } else { 1.0 },
        segments: preset.circle_segments,
        rune_count: (6 + spell.tier * 2).min(18),
        rotation_speed: preset.rune_rotation_speed * (1.0 + spell.tier as f32 * 0.08),
        primary_rgb: primary,
        secondary_rgb: secondary,
        core_rgb: core,
        glow_intensity: (glow * preset.glow_strength).clamp(0.3, 2.4),
        elevation: 0.12 + spell.tier as f32 * 0.06,
        duration_ticks: 24 + spell.tier as u16 * 8 + if overcast { 12 } else { 0 },
        counter_rotate: layers >= 2,
        texture_key: circle_tex,
    };

    queue.push(VfxEvent::CastCircle(circle.clone()));

    match spell.kind.as_str() {
        "storm" | "light" => {
            screen_fx.on_thunder_storm(preset);
            queue.push(VfxEvent::LightningStorm(LightningBoltVfx {
                segments: if preset.circle_segments >= 48 { 18 } else { 10 },
                forks: if overcast { 5 } else { 3 },
                thickness: 0.22 + spell.tier as f32 * 0.05,
                core_rgb: Rgb::WHITE,
                glow_rgb: primary,
                ground_ring_radius: 4.5 + spell.tier as f32 * 0.8,
                duration_ticks: 18,
            }));
        }
        "heal" => {
            queue.push(VfxEvent::HealingHelix {
                primary_rgb: primary,
                secondary_rgb: secondary,
                radius: 1.5 + spell.tier as f32 * 0.25,
                height: 2.8 + spell.tier as f32 * 0.3,
                particles: scale_particles(22, preset, boost),
                duration_ticks: 28,
            });
        }
        "shield" | "wall" => {
            queue.push(VfxEvent::BarrierDome {
                primary_rgb: primary,
                secondary_rgb: secondary,
                radius: 2.6 + spell.tier as f32 * 0.45,
                hex_density: (2 + spell.tier / 2).min(5),
                duration_ticks: 40 + spell.tier as u16 * 10,
            });
        }
        "summon" => {
            queue.push(VfxEvent::SummonPortal {
                circle,
                pillar_height: 5.5 + spell.tier as f32 * 1.1,
                particles: scale_particles(30, preset, boost),
            });
            screen_fx.trigger_flash(secondary, 0.38, preset);
        }
        "dash" => {
            queue.push(VfxEvent::WindVortex {
                primary_rgb: primary,
                secondary_rgb: secondary,
                radius: 1.8 + spell.tier as f32 * 0.2,
                ribbons: 3,
                particles: scale_particles(18, preset, boost),
                duration_ticks: 16,
            });
        }
        "proj" => {
            queue.push(VfxEvent::ProjectileTrail {
                school: spell.school.clone(),
                particle_kind,
                primary_rgb: primary,
                secondary_rgb: secondary,
                count: scale_particles(16, preset, boost),
                helix_turns: if spell.school == "earth" || spell.school == "water" {
                    2.5
                } else {
                    1.2
                },
                speed: 1.4 + spell.tier as f32 * 0.2,
            });
            queue.push(VfxEvent::SpellImpact {
                school: spell.school.clone(),
                kind: spell.kind.clone(),
                primary_rgb: primary,
                core_rgb: core,
                radius: 1.6 + spell.tier as f32 * 0.35,
                particles: scale_particles(20, preset, boost),
                shockwave_rings: if overcast || spell.tier >= 3 { 2 } else { 1 },
                duration_ticks: 14,
            });
        }
        _ => {
            // "aoe", "buff", and any custom kinds
            queue.push(VfxEvent::SpellImpact {
                school: spell.school.clone(),
                kind: spell.kind.clone(),
                primary_rgb: primary,
                core_rgb: core,
                radius: 2.8 + spell.tier as f32 * 0.55,
                particles: scale_particles(26, preset, boost),
                shockwave_rings: if overcast { 3 } else { 2 },
                duration_ticks: 20,
            });
            if spell.kind == "aoe" {
                screen_fx.trigger_shake(0.35 + spell.tier as f32 * 0.08, preset);
            }
        }
    }
}

/// Generates melee slash arc VFX tied directly to combo step, counter state, and sword school.
pub fn emit_sword_slash_vfx(
    combat: &CombatState,
    is_finisher: bool,
    is_counter: bool,
    sword_def: Option<&SwordDef>,
    preset: &GraphicsPreset,
    queue: &mut VfxQueue,
    screen_fx: &mut ScreenFxState,
) {
    let mut primary = school_accent_color(combat.school);
    let mut core = Rgb::WHITE;
    if is_counter {
        primary = Rgb::CRIMSON;
        core = Rgb::GOLD;
    } else if is_finisher {
        primary = primary.lerp(Rgb::CRIMSON, 0.45);
    }

    let step = combat.combo_step.clamp(1, 3);
    let (angle_deg, sweep_deg, radius, thickness) = match step {
        1 => (-35.0, 115.0, 2.5, 0.22),
        2 => (40.0, 130.0, 2.7, 0.26),
        _ => (-12.0, 185.0, 3.3, 0.36),
    };

    let tier_boost = sword_def.map(|s| 1.0 + s.tier as f32 * 0.1).unwrap_or(1.0);
    let tex = match combat.school {
        SwordSchool::SwordGod => "mushoku_tensei_rust:vfx/slash_sword_god",
        SwordSchool::WaterGod => "mushoku_tensei_rust:vfx/slash_water_god",
        SwordSchool::NorthGod => "mushoku_tensei_rust:vfx/slash_north_god",
        SwordSchool::None => "mushoku_tensei_rust:vfx/slash_sword_god",
    };

    let hitstop = if is_finisher || is_counter { 3 } else { 0 };
    let shake = if is_counter {
        0.55
    } else if is_finisher {
        0.42
    } else {
        0.14
    };

    if hitstop > 0 {
        screen_fx.trigger_hitstop(hitstop, preset);
    }
    screen_fx.trigger_shake(shake, preset);
    screen_fx.pulse_dynamic_light(primary, if is_finisher { 1.0 } else { 0.55 }, preset);
    if is_counter || is_finisher {
        screen_fx.trigger_chromatic(0.32, preset);
    }

    queue.push(VfxEvent::SwordSlash(SlashArcVfx {
        school: combat.school,
        combo_step: step,
        angle_deg,
        sweep_deg,
        radius: radius * tier_boost,
        thickness,
        segments: preset.slash_segments,
        primary_rgb: primary,
        core_rgb: core,
        afterimages: if is_finisher {
            preset.max_afterimages.min(3)
        } else {
            u8::from(preset.max_afterimages >= 2)
        },
        sparks: scale_particles(if is_finisher { 24 } else { 10 }, preset, tier_boost),
        hitstop_ticks: hitstop,
        shake,
        is_finisher,
        is_counter,
        texture_key: tex.into(),
    }));
}

pub fn emit_perfect_parry_vfx(
    preset: &GraphicsPreset,
    queue: &mut VfxQueue,
    screen_fx: &mut ScreenFxState,
) {
    screen_fx.on_perfect_parry(preset);
    queue.push(VfxEvent::PerfectParryBurst {
        primary_rgb: Rgb::AZURE,
        core_rgb: Rgb::WHITE,
        ring_radius: 2.2,
        sparks: scale_particles(26, preset, 1.0),
        hitstop_ticks: (4.0 * preset.hitstop_scale).round() as u8,
    });
}

pub fn emit_school_skill_vfx(
    school: SwordSchool,
    rank: u8,
    preset: &GraphicsPreset,
    queue: &mut VfxQueue,
    screen_fx: &mut ScreenFxState,
) {
    let rank_boost = 1.0 + rank as f32 * 0.12;
    match school {
        SwordSchool::SwordGod => {
            screen_fx.on_longsword_of_light(preset);
            queue.push(VfxEvent::LongswordDash {
                beam_length: 9.0 + rank as f32 * 1.2,
                afterimages: preset.max_afterimages,
                primary_rgb: Rgb::GOLD,
                core_rgb: Rgb::WHITE,
                sonic_rings: if preset.max_afterimages >= 3 { 3 } else { 1 },
            });
        }
        SwordSchool::WaterGod => {
            screen_fx.trigger_flash(Rgb::AZURE, 0.35, preset);
            screen_fx.pulse_dynamic_light(Rgb::AZURE, 1.2, preset);
            queue.push(VfxEvent::WaterCounterWave {
                radius: 3.4 + rank as f32 * 0.35,
                ribbons: 4,
                primary_rgb: Rgb::AZURE,
                core_rgb: Rgb::WHITE,
                sparks: scale_particles(22, preset, rank_boost),
            });
        }
        SwordSchool::NorthGod => {
            screen_fx.trigger_chromatic(0.45, preset);
            screen_fx.pulse_dynamic_light(Rgb::VIOLET, 0.9, preset);
            queue.push(VfxEvent::ShadowDecoy {
                afterimages: preset.max_afterimages,
                smoke_particles: scale_particles(24, preset, rank_boost),
                primary_rgb: Rgb::VIOLET,
                blind_ring_radius: 3.8 + rank as f32 * 0.3,
            });
        }
        SwordSchool::None => {}
    }
}

pub fn emit_touki_pulse(
    combat: &CombatState,
    preset: &GraphicsPreset,
    queue: &mut VfxQueue,
) {
    if !combat.touki_active {
        return;
    }
    let intensity = 0.55 + combat.sword_rank as f32 * 0.12;
    queue.push(VfxEvent::ToukiPulse {
        school: combat.school,
        primary_rgb: school_accent_color(combat.school),
        particles: scale_particles(10, preset, intensity),
        intensity,
    });
}
