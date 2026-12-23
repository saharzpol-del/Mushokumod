pub mod combat;
pub mod data;
pub mod graphics;
pub mod guild;
pub mod staff;
pub mod vfx;

use serde::Deserialize;

use crate::data::*;

#[derive(Deserialize)]
struct SpellsFile {
    spells: Vec<SpellDef>,
}
#[derive(Deserialize)]
struct SwordsFile {
    skills: Vec<SwordDef>,
}
#[derive(Deserialize)]
struct StavesFile {
    staves: Vec<StaffDef>,
}
#[derive(Deserialize)]
struct GuildFile {
    contracts: Vec<ContractDef>,
}
#[derive(Deserialize)]
struct LocationsFile {
    locations: Vec<LocationDef>,
}
#[derive(Deserialize)]
struct SpiritsFile {
    spirits: Vec<SpiritDef>,
}
#[derive(Deserialize)]
struct MastersFile {
    masters: Vec<MasterDef>,
}
#[derive(Deserialize)]
struct ShopFile {
    items: Vec<ShopItemDef>,
}

/// Full Mushoku Tensei catalog embedded at compile time (zero disk I/O overhead on Android).
pub struct Catalog {
    pub spells: Vec<SpellDef>,
    pub swords: Vec<SwordDef>,
    pub staves: Vec<StaffDef>,
    pub contracts: Vec<ContractDef>,
    pub locations: Vec<LocationDef>,
    pub spirits: Vec<SpiritDef>,
    pub masters: Vec<MasterDef>,
    pub shop: Vec<ShopItemDef>,
    pub graphics: GraphicsConfig,
}

impl Catalog {
    pub fn load_embedded() -> Result<Self, serde_json::Error> {
        let spells: SpellsFile = serde_json::from_str(include_str!("../data/spells.json"))?;
        let swords: SwordsFile = serde_json::from_str(include_str!("../data/swords.json"))?;
        let staves: StavesFile = serde_json::from_str(include_str!("../data/staves.json"))?;
        let contracts: GuildFile =
            serde_json::from_str(include_str!("../data/guild_contracts.json"))?;
        let locations: LocationsFile =
            serde_json::from_str(include_str!("../data/world_locations.json"))?;
        let spirits: SpiritsFile = serde_json::from_str(include_str!("../data/spirits.json"))?;
        let masters: MastersFile = serde_json::from_str(include_str!("../data/masters.json"))?;
        let shop: ShopFile = serde_json::from_str(include_str!("../data/alchemy_shop.json"))?;
        let graphics: GraphicsConfig =
            serde_json::from_str(include_str!("../data/graphics_presets.json"))?;
        Ok(Self {
            spells: spells.spells,
            swords: swords.skills,
            staves: staves.staves,
            contracts: contracts.contracts,
            locations: locations.locations,
            spirits: spirits.spirits,
            masters: masters.masters,
            shop: shop.items,
            graphics,
        })
    }

    pub fn staff_by_id(&self, id: &str) -> Option<&StaffDef> {
        self.staves.iter().find(|s| s.id == id)
    }

    pub fn preset_by_id(&self, id: &str) -> Option<&GraphicsPreset> {
        self.graphics.presets.iter().find(|p| p.id == id)
    }

    pub fn default_preset(&self) -> &GraphicsPreset {
        self.preset_by_id("balanced")
            .unwrap_or(&self.graphics.presets[0])
    }
}

/// Safe compass arrow between player (px, pz) and landmark (lx, lz).
pub fn compass_arrow(px: f32, pz: f32, lx: f32, lz: f32) -> (&'static str, u32) {
    let dx = lx - px;
    let dz = lz - pz;
    let dist = (dx * dx + dz * dz).sqrt().round() as u32;
    let deg = dz.atan2(dx).to_degrees();
    let arrow = if (-22.5..22.5).contains(&deg) {
        "→"
    } else if (22.5..67.5).contains(&deg) {
        "↘"
    } else if (67.5..112.5).contains(&deg) {
        "↓"
    } else if (112.5..157.5).contains(&deg) {
        "↙"
    } else if (-67.5..-22.5).contains(&deg) {
        "↗"
    } else if (-112.5..-67.5).contains(&deg) {
        "↑"
    } else if (-157.5..-112.5).contains(&deg) {
        "↖"
    } else {
        "←"
    };
    (arrow, dist)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::combat::{CombatState, DemonEye, SwordSchool};
    use crate::graphics::ScreenFxState;
    use crate::staff::{StaffState, effective_spell_stats};
    use crate::vfx::{
        VfxEvent, VfxQueue, emit_perfect_parry_vfx, emit_school_skill_vfx, emit_spell_vfx,
        emit_sword_slash_vfx,
    };

    #[test]
    fn loads_all_embedded_catalog_files() {
        let cat = Catalog::load_embedded().expect("all JSON databases must deserialize");
        assert_eq!(cat.spells.len(), 215);
        assert_eq!(cat.swords.len(), 150);
        assert_eq!(cat.staves.len(), 12);
        assert_eq!(cat.contracts.len(), 140);
        assert_eq!(cat.locations.len(), 27);
        assert_eq!(cat.spirits.len(), 5);
        assert_eq!(cat.masters.len(), 8);
        assert_eq!(cat.shop.len(), 7);
        assert_eq!(cat.graphics.presets.len(), 3);
        assert_eq!(cat.graphics.school_palettes.len(), 8);
    }

    #[test]
    fn staff_affinity_upgrade_and_overcast_boost_spells() {
        let cat = Catalog::load_embedded().unwrap();
        let water_spell = cat
            .spells
            .iter()
            .find(|s| s.school == "water")
            .expect("water spell");
        let aqua = cat.staff_by_id("aqua_heartia").expect("aqua heartia");
        let combat = CombatState::default();

        let bare = effective_spell_stats(water_spell, None, 0, false, &combat);
        let equipped = effective_spell_stats(water_spell, Some(aqua), 3, false, &combat);
        let overcast = effective_spell_stats(water_spell, Some(aqua), 3, true, &combat);

        assert!(equipped.affinity_matched);
        assert!(equipped.damage > bare.damage);
        assert!(equipped.mp_cost < bare.mp_cost);
        assert!(equipped.cast_sec < bare.cast_sec);
        assert!(overcast.overcast);
        assert!(overcast.damage > equipped.damage);
        assert!(overcast.circle_scale > equipped.circle_scale);

        let mut staff_state = StaffState::default();
        staff_state.equip(aqua, 0);
        staff_state.begin_channel();
        for _ in 0..25 {
            staff_state.tick(Some(aqua));
        }
        assert!(staff_state.is_overcast_ready());
        assert!(staff_state.consume_on_cast(Some(aqua)));
        assert_eq!(staff_state.charges_ready, aqua.max_charges - 1);
    }

    #[test]
    fn spell_vfx_and_graphics_budgets_scale() {
        let cat = Catalog::load_embedded().unwrap();
        let storm = cat
            .spells
            .iter()
            .find(|s| s.kind == "storm")
            .expect("storm spell");
        let roxy = cat.staff_by_id("roxy_migrud_staff").unwrap();

        let low = cat.preset_by_id("android_low").unwrap();
        let ultra = cat.preset_by_id("anime_ultra").unwrap();

        let mut q_low = VfxQueue::default();
        let mut fx_low = ScreenFxState::default();
        emit_spell_vfx(
            storm,
            Some(roxy),
            true,
            &cat.graphics.school_palettes,
            low,
            &mut q_low,
            &mut fx_low,
        );

        let mut q_ultra = VfxQueue::default();
        let mut fx_ultra = ScreenFxState::default();
        emit_spell_vfx(
            storm,
            Some(roxy),
            true,
            &cat.graphics.school_palettes,
            ultra,
            &mut q_ultra,
            &mut fx_ultra,
        );

        assert!(fx_ultra.flash_alpha > fx_low.flash_alpha);
        assert!(fx_ultra.shake_intensity > fx_low.shake_intensity);
        assert!(fx_ultra.sky_tint_alpha > 0.0);

        let low_events = q_low.drain_all();
        let ultra_events = q_ultra.drain_all();
        assert!(low_events.iter().any(|e| matches!(e, VfxEvent::LightningStorm(_))));
        assert!(ultra_events.iter().any(|e| matches!(e, VfxEvent::StaffOvercastNova { .. })));

        let low_circle_seg = low_events.iter().find_map(|e| match e {
            VfxEvent::CastCircle(c) => Some(c.segments),
            _ => None,
        });
        let ultra_circle_seg = ultra_events.iter().find_map(|e| match e {
            VfxEvent::CastCircle(c) => Some(c.segments),
            _ => None,
        });
        assert!(ultra_circle_seg.unwrap() > low_circle_seg.unwrap());
    }

    #[test]
    fn sword_combo_parry_and_school_skills_emit_vfx() {
        let cat = Catalog::load_embedded().unwrap();
        let preset = cat.default_preset();
        let mut combat = CombatState {
            school: SwordSchool::SwordGod,
            teacher_spoken: true,
            touki_active: true,
            demon_eye: DemonEye::Foresight,
            demon_eye_active: true,
            ..CombatState::default()
        };
        let mut queue = VfxQueue::default();
        let mut fx = ScreenFxState::default();

        for _ in 0..3 {
            let (_, finisher, counter) = combat.calc_melee_hit(10.0);
            emit_sword_slash_vfx(&combat, finisher, counter, None, preset, &mut queue, &mut fx);
        }
        let slashes: Vec<_> = queue.drain_all();
        assert_eq!(slashes.len(), 3);
        assert!(matches!(&slashes[2], VfxEvent::SwordSlash(s) if s.is_finisher));

        emit_perfect_parry_vfx(preset, &mut queue, &mut fx);
        emit_school_skill_vfx(SwordSchool::SwordGod, 3, preset, &mut queue, &mut fx);
        assert!(fx.hitstop_ticks > 0);
        let events = queue.drain_all();
        assert!(events.iter().any(|e| matches!(e, VfxEvent::PerfectParryBurst { .. })));
        assert!(events.iter().any(|e| matches!(e, VfxEvent::LongswordDash { .. })));

        for _ in 0..20 {
            fx.tick(&combat, preset);
        }
        assert!(fx.flash_alpha < 0.05);
        assert!(fx.vignette_alpha > 0.0); // Demon Eye vignette stays active
    }

    #[test]
    fn vfx_queue_respects_capacity() {
        let mut q = VfxQueue::with_capacity(2);
        q.push(VfxEvent::PerfectParryBurst {
            primary_rgb: crate::graphics::Rgb::AZURE,
            core_rgb: crate::graphics::Rgb::WHITE,
            ring_radius: 1.0,
            sparks: 5,
            hitstop_ticks: 1,
        });
        q.push(VfxEvent::PerfectParryBurst {
            primary_rgb: crate::graphics::Rgb::GOLD,
            core_rgb: crate::graphics::Rgb::WHITE,
            ring_radius: 2.0,
            sparks: 6,
            hitstop_ticks: 2,
        });
        q.push(VfxEvent::PerfectParryBurst {
            primary_rgb: crate::graphics::Rgb::CRIMSON,
            core_rgb: crate::graphics::Rgb::WHITE,
            ring_radius: 3.0,
            sparks: 7,
            hitstop_ticks: 3,
        });
        assert_eq!(q.len(), 2);
    }
}
