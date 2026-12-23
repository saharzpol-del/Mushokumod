use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SwordSchool {
    None,
    SwordGod,
    WaterGod,
    NorthGod,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DemonEye {
    None,
    Foresight,
    MagicPower,
    XRay,
    Void,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CombatState {
    pub mana: f32,
    pub max_mana: f32,
    pub stamina: f32,
    pub max_stamina: f32,
    pub touki_active: bool,
    pub combo_step: u8,
    pub combo_reset_ticks: u32,
    pub parry_ticks: u32,
    pub parry_cooldown: u32,
    pub counter_ticks: u32,
    pub dodge_ticks: u32,
    pub dodge_cooldown: u32,
    pub school_cooldown: u32,
    pub school: SwordSchool,
    pub teacher_spoken: bool,
    pub sword_rank: u8,
    pub sword_kills: u32,
    pub training_pts: u32,
    pub demon_eye: DemonEye,
    pub demon_eye_active: bool,
}

impl Default for CombatState {
    fn default() -> Self {
        Self {
            mana: 120.0, max_mana: 120.0,
            stamina: 100.0, max_stamina: 100.0,
            touki_active: false,
            combo_step: 0, combo_reset_ticks: 0,
            parry_ticks: 0, parry_cooldown: 0,
            counter_ticks: 0, dodge_ticks: 0, dodge_cooldown: 0,
            school_cooldown: 0,
            school: SwordSchool::None,
            teacher_spoken: false,
            sword_rank: 0, sword_kills: 0, training_pts: 0,
            demon_eye: DemonEye::None, demon_eye_active: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum IncomingResult {
    TakeDamage(f32),
    Dodged,
    PerfectParry { refund_stamina: f32, refund_mana: f32, counter_ticks: u32 },
}

#[derive(Debug, Clone)]
pub enum SchoolSkillResult {
    LongswordOfLight { damage: f32, dash_speed: f32 },
    WaterCounter { damage: f32, parry_ticks: u32 },
    ShadowFeint { damage: f32, blind_ticks: u32 },
    Locked(&'static str),
    OnCooldown(u32),
    LowStamina,
}

impl CombatState {
    /// 20 TPS tick update — zero allocations.
    pub fn tick(&mut self, mana_regen_lvl: u8) {
        let mp_regen = (3.5 + mana_regen_lvl as f32 * 1.2) / 20.0;
        self.mana = (self.mana + mp_regen).min(self.max_mana);
        self.stamina = (self.stamina + 14.0 / 20.0).min(self.max_stamina);

        if self.combo_reset_ticks > 0 {
            self.combo_reset_ticks -= 1;
            if self.combo_reset_ticks == 0 { self.combo_step = 0; }
        }
        self.parry_ticks = self.parry_ticks.saturating_sub(1);
        self.parry_cooldown = self.parry_cooldown.saturating_sub(1);
        self.counter_ticks = self.counter_ticks.saturating_sub(1);
        self.dodge_ticks = self.dodge_ticks.saturating_sub(1);
        self.dodge_cooldown = self.dodge_cooldown.saturating_sub(1);
        self.school_cooldown = self.school_cooldown.saturating_sub(1);

        if self.touki_active {
            if self.mana < 0.15 { self.touki_active = false; }
            else { self.mana -= 0.1; } // 2 MP/s
        }
        if self.demon_eye_active && self.demon_eye != DemonEye::None {
            if self.mana < 0.05 { self.demon_eye_active = false; }
            else { self.mana -= 0.05; }
        }
    }

    pub fn trigger_parry(&mut self, has_water_blade: bool) -> bool {
        if self.parry_cooldown > 0 || self.stamina < 10.0 { return false; }
        self.stamina -= 10.0;
        let mut window = if self.school == SwordSchool::WaterGod { 11 } else { 7 }; // 0.55s vs 0.35s
        if self.demon_eye_active && self.demon_eye == DemonEye::Foresight { window += 4; }
        if has_water_blade { window += 2; }
        self.parry_ticks = window;
        self.parry_cooldown = 20;
        true
    }

    pub fn trigger_dodge(&mut self) -> bool {
        if self.dodge_cooldown > 0 || self.stamina < 18.0 { return false; }
        self.stamina -= 18.0;
        self.dodge_ticks = 10; // 0.5s i-frames
        self.dodge_cooldown = 22;
        true
    }

    pub fn on_incoming_damage(&mut self, dmg: f32) -> IncomingResult {
        if self.dodge_ticks > 0 { return IncomingResult::Dodged; }
        if self.parry_ticks > 0 {
            self.parry_ticks = 0;
            self.counter_ticks = 35; // 1.75s Counter-Slash window
            self.stamina = (self.stamina + 30.0).min(self.max_stamina);
            self.mana = (self.mana + 12.0).min(self.max_mana);
            return IncomingResult::PerfectParry { refund_stamina: 30.0, refund_mana: 12.0, counter_ticks: 35 };
        }
        IncomingResult::TakeDamage(dmg)
    }

    pub fn calc_melee_hit(&mut self, base_dmg: f32) -> (f32, bool, bool) {
        self.combo_step = (self.combo_step % 3) + 1;
        self.combo_reset_ticks = 45;
        let is_finisher = self.combo_step == 3;
        let mut total = base_dmg * if is_finisher { 1.75 } else if self.combo_step == 2 { 1.20 } else { 1.0 };
        let is_counter = self.counter_ticks > 0;
        if is_counter {
            total += 9.0;
            self.counter_ticks = 0;
        }
        (total, is_finisher, is_counter)
    }

    pub fn trigger_school_skill(&mut self, has_sword_god_blade: bool) -> SchoolSkillResult {
        if self.school == SwordSchool::None { return SchoolSkillResult::Locked("Сначала вступи в школу меча!"); }
        if !self.teacher_spoken { return SchoolSkillResult::Locked("Сначала поговори с учителем своей школы!"); }
        if self.school_cooldown > 0 { return SchoolSkillResult::OnCooldown(self.school_cooldown); }
        if self.stamina < 25.0 { return SchoolSkillResult::LowStamina; }

        self.stamina -= 25.0;
        self.school_cooldown = 65u32.saturating_sub(self.sword_rank as u32 * 4).max(30);
        let bonus = 1.0 + self.sword_rank as f32 * 0.15;
        self.training_pts += 1;
        self.update_rank();

        match self.school {
            SwordSchool::SwordGod => SchoolSkillResult::LongswordOfLight {
                damage: 18.0 * bonus + if has_sword_god_blade { 5.0 } else { 0.0 },
                dash_speed: 2.1,
            },
            SwordSchool::WaterGod => {
                self.parry_ticks = 18;
                self.counter_ticks = 45;
                SchoolSkillResult::WaterCounter { damage: 13.0 * bonus, parry_ticks: 18 }
            }
            SwordSchool::NorthGod => SchoolSkillResult::ShadowFeint { damage: 15.0 * bonus, blind_ticks: 50 },
            SwordSchool::None => unreachable!(),
        }
    }

    pub fn update_rank(&mut self) {
        let score = self.sword_kills * 2 + self.training_pts;
        self.sword_rank = (score / 25).min(6) as u8;
    }
}
