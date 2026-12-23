use std::collections::HashSet;
use serde::{Deserialize, Serialize};
use crate::data::ContractDef;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GuildState {
    pub rank: String,
    pub rep: u32,
    pub coins: u32,
    pub skill_points: u32,
    pub active_contract_id: Option<String>,
    pub active_progress: u32,
    pub completed: HashSet<String>,
}

impl Default for GuildState {
    fn default() -> Self {
        Self {
            rank: "F".into(),
            rep: 0,
            coins: 100,
            skill_points: 2,
            active_contract_id: None,
            active_progress: 0,
            completed: HashSet::new(),
        }
    }
}

impl GuildState {
    pub fn rank_index(r: &str) -> u8 {
        match r { "E" => 1, "D" => 2, "C" => 3, "B" => 4, "A" => 5, "S" => 6, _ => 0 }
    }

    pub fn accept(&mut self, c: &ContractDef) -> Result<(), &'static str> {
        if Self::rank_index(&c.rank) > Self::rank_index(&self.rank) {
            return Err("Недостаточный ранг Гильдии для этого контракта.");
        }
        self.active_contract_id = Some(c.id.clone());
        self.active_progress = 0;
        Ok(())
    }

    pub fn on_kill(&mut self, target_needed: u32) -> bool {
        if self.active_contract_id.is_some() && self.active_progress < target_needed {
            self.active_progress += 1;
            self.coins += 8;
            return self.active_progress >= target_needed;
        }
        false
    }

    pub fn claim(&mut self, c: &ContractDef) -> Result<(u32, u32, u32), &'static str> {
        if self.active_contract_id.as_deref() != Some(&c.id) {
            return Err("Этот контракт не активен.");
        }
        if c.kind != "travel" && self.active_progress < c.target {
            return Err("Контракт ещё не выполнен.");
        }
        self.coins += c.gold;
        self.rep += c.rep;
        self.skill_points += 1;
        self.completed.insert(c.id.clone());
        self.active_contract_id = None;
        self.active_progress = 0;
        Ok((c.gold, c.rep, c.xp))
    }

    pub fn try_rank_up(&mut self) -> Option<&'static str> {
        let count = self.completed.len();
        let next = match self.rank.as_str() {
            "F" if count >= 3  && self.rep >= 30  => Some("E"),
            "E" if count >= 7  && self.rep >= 80  => Some("D"),
            "D" if count >= 12 && self.rep >= 160 => Some("C"),
            "C" if count >= 18 && self.rep >= 280 => Some("B"),
            "B" if count >= 25 && self.rep >= 450 => Some("A"),
            "A" if count >= 35 && self.rep >= 700 => Some("S"),
            _ => None,
        }?;
        self.rank = next.into();
        self.skill_points += 2;
        Some(next)
    }
}
