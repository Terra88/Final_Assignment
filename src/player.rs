// Made By: Terra88(Tero.H)
// MIT Licence
use crate::item::{Item, ItemKind};

pub struct Player {
    pub name: String,
    pub hp: u32,
    pub max_hp: u32,
    pub stress: u32,
    pub max_stress: u32, //300 = instant death
    pub base_damage: u32,
    pub guarding: bool,
    pub inventory: Vec<Item>,
}

impl Player {
    pub fn new_crusader() -> Self {
        Self {
            name: "Crusader".to_string(),
            hp: 100,
            max_hp: 100,
            stress: 0,
            max_stress: 300,
            base_damage: 13,
            guarding: false,
            inventory: vec![
                Item::new(
                    "Torch",
                    "Restores 40 TorchLight",
                    ItemKind::Torch { light_restore: 40 },
                ),
                Item::new(
                    "Laudanum",
                    "Calms the mind, reducing Stress by 35. and healing 10.",
                    ItemKind::Laudanum { stress_relief: 35, heal: 10 },
                ),
            ],
        }
    }

    pub fn total_damage(&self) -> u32 {
        let weapon_bonus: u32 = self
            .inventory
            .iter()
            .filter_map(|item| match item.kind {
                ItemKind::Weapon { bonus_dmg } => Some(bonus_dmg),
                _ => None,
            })
            .max()
            .unwrap_or(0);
        self.base_damage + weapon_bonus
    }

    pub fn is_afflicted(&self) -> bool {
        self.stress >= 100
    }

    pub fn is_alive(&self) -> bool {
        self.hp > 0 && self.stress < self.max_stress
    }

    pub fn take_damage(&mut self, raw_amount: u32) -> u32 {
        let mut dmg = raw_amount;
        if self.is_afflicted() {
            dmg = (dmg * 125) / 100; // +25% damage taken at >= 100 stress
        }
        if self.guarding {
            dmg /= 2;
        }
        self.hp = self.hp.saturating_sub(dmg);
        dmg
    }

    pub fn add_stress(&mut self, amount: u32) {
        self.stress = (self.stress + amount).min(self.max_stress);
    }

    pub fn reduce_stress(&mut self, amount: u32) {
        self.stress = self.stress.saturating_sub(amount);
    }

    pub fn heal(&mut self, amount: u32) {
        self.hp = (self.hp + amount).min(self.max_hp);
    }

}