use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpellDef {
    pub id: String,
    pub num: u32,
    pub name: String,
    pub school: String,
    #[serde(default)]
    pub col: String,
    pub tier: u8,
    pub kind: String,
    pub mp: u32,
    pub cd: f32,
    #[serde(rename = "castSec", default = "default_cast_sec")]
    pub cast_sec: f32,
    pub dmg: u32,
    pub desc: String,
}
fn default_cast_sec() -> f32 {
    0.5
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SwordDef {
    pub id: String,
    pub num: u32,
    pub name: String,
    pub school: String,
    #[serde(default)]
    pub col: String,
    pub tier: u8,
    pub kind: String,
    #[serde(default = "default_stam")]
    pub stam: u32,
    #[serde(default = "default_cd")]
    pub cd: f32,
    #[serde(default = "default_dmg")]
    pub dmg: u32,
    pub desc: String,
}
fn default_stam() -> u32 {
    16
}
fn default_cd() -> f32 {
    1.5
}
fn default_dmg() -> u32 {
    9
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StaffDef {
    pub id: String,
    pub name: String,
    pub tier: u8,
    pub element: String,
    pub rarity: String,
    #[serde(rename = "spellPowerMult")]
    pub spell_power_mult: f32,
    #[serde(rename = "mpCostMult")]
    pub mp_cost_mult: f32,
    #[serde(rename = "castSpeedMult")]
    pub cast_speed_mult: f32,
    #[serde(rename = "cooldownMult")]
    pub cooldown_mult: f32,
    #[serde(rename = "critChance")]
    pub crit_chance: f32,
    #[serde(rename = "maxCharges")]
    pub max_charges: u8,
    #[serde(rename = "chargePerSec")]
    pub charge_per_sec: f32,
    #[serde(rename = "orbColor")]
    pub orb_color: String,
    #[serde(rename = "beamColor")]
    pub beam_color: String,
    #[serde(rename = "glowIntensity")]
    pub glow_intensity: f32,
    #[serde(rename = "textureKey")]
    pub texture_key: String,
    #[serde(rename = "modelKey")]
    pub model_key: String,
    #[serde(rename = "passiveName")]
    pub passive_name: String,
    #[serde(rename = "passiveDesc")]
    pub passive_desc: String,
    pub lore: String,
    pub recipe: Vec<String>,
    #[serde(rename = "unlockHint")]
    pub unlock_hint: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContractDef {
    pub id: String,
    pub rank: String,
    pub num: u32,
    pub title: String,
    pub goal: String,
    pub cat: String,
    pub gold: u32,
    pub rep: u32,
    pub xp: u32,
    pub target: u32,
    pub kind: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LocationDef {
    pub id: String,
    pub name: String,
    pub x: i32,
    pub z: i32,
    pub danger: String,
    pub category: String,
    pub desc: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpiritDef {
    pub id: String,
    pub name: String,
    pub element: String,
    pub cost: u32,
    #[serde(rename = "mpPerSec")]
    pub mp_per_sec: f32,
    pub dmg: f32,
    pub buff: String,
    pub desc: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MasterDef {
    pub id: String,
    pub name: String,
    pub role: String,
    pub x: i32,
    pub z: i32,
    pub reward: String,
    pub school: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShopItemDef {
    pub id: String,
    pub name: String,
    pub price: u32,
    pub desc: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GraphicsPreset {
    pub id: String,
    pub label: String,
    #[serde(rename = "maxParticlesPerEvent")]
    pub max_particles_per_event: u16,
    #[serde(rename = "circleSegments")]
    pub circle_segments: u16,
    #[serde(rename = "slashSegments")]
    pub slash_segments: u16,
    #[serde(rename = "maxAfterimages")]
    pub max_afterimages: u8,
    #[serde(rename = "glowStrength")]
    pub glow_strength: f32,
    #[serde(rename = "dynamicLightRadius")]
    pub dynamic_light_radius: f32,
    #[serde(rename = "screenFlashStrength")]
    pub screen_flash_strength: f32,
    #[serde(rename = "screenShakeStrength")]
    pub screen_shake_strength: f32,
    #[serde(rename = "chromaticAberration")]
    pub chromatic_aberration: bool,
    #[serde(rename = "emissiveTextures")]
    pub emissive_textures: bool,
    #[serde(rename = "vignetteEnabled")]
    pub vignette_enabled: bool,
    #[serde(rename = "runeRotationSpeed")]
    pub rune_rotation_speed: f32,
    #[serde(rename = "hitstopScale")]
    pub hitstop_scale: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SchoolPalette {
    pub school: String,
    pub primary: String,
    pub secondary: String,
    pub core: String,
    #[serde(rename = "circleTexture")]
    pub circle_texture: String,
    #[serde(rename = "particleKind")]
    pub particle_kind: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HudConfig {
    #[serde(rename = "manaBarColor")]
    pub mana_bar_color: String,
    #[serde(rename = "manaBarGlow")]
    pub mana_bar_glow: String,
    #[serde(rename = "staminaBarColor")]
    pub stamina_bar_color: String,
    #[serde(rename = "staminaBarGlow")]
    pub stamina_bar_glow: String,
    #[serde(rename = "staffChargeColor")]
    pub staff_charge_color: String,
    #[serde(rename = "staffOvercastColor")]
    pub staff_overcast_color: String,
    #[serde(rename = "toukiAuraColor")]
    pub touki_aura_color: String,
    #[serde(rename = "parryReadyColor")]
    pub parry_ready_color: String,
    #[serde(rename = "counterReadyColor")]
    pub counter_ready_color: String,
    #[serde(rename = "comboColors")]
    pub combo_colors: Vec<String>,
    #[serde(rename = "showMagicCircleOverlay")]
    pub show_magic_circle_overlay: bool,
    #[serde(rename = "showDemonEyeVignette")]
    pub show_demon_eye_vignette: bool,
    #[serde(rename = "showStaffChargeArc")]
    pub show_staff_charge_arc: bool,
    #[serde(rename = "showComboCounter")]
    pub show_combo_counter: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GraphicsConfig {
    pub presets: Vec<GraphicsPreset>,
    #[serde(rename = "schoolPalettes")]
    pub school_palettes: Vec<SchoolPalette>,
    pub hud: HudConfig,
}
