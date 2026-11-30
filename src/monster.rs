// Made By: Terra88(Tero.H)
// MIT Licence
#[derive(Debug, Clone, PartialEq)]
pub enum MonsterKind {
    Skeleton, //monster
    Ghoul, //monster
    Vampire, //boss
}

#[derive(Debug)]
pub struct Monster {
    pub name: String,
    pub kind: MonsterKind,
    pub hp: u32,
    pub max_hp: u32,
    pub attack: u32,
    pub stress_attack: u32,
}

impl Monster {
    pub fn new_skeleton() -> Self {
        Self {
            name: "Rattle-Bone Skeleton".to_string(),
            kind: MonsterKind::Skeleton,
            hp: 35, 
            max_hp: 35,
            attack: 9,
            stress_attack: 12,
        }
    }

    pub fn new_ghoul() -> Self {
        Self {
            name: "Festering Ghoul".to_string(),
            kind: MonsterKind::Ghoul,
            hp: 55,
            max_hp: 55,
            attack: 12,
            stress_attack: 22,
        }
    }

    pub fn new_vampire() -> Self {
        Self {
            name: "Crimson Count (Boss)".to_string(),
            kind: MonsterKind::Vampire,
            hp: 110,
            max_hp: 110,
            attack: 16,
            stress_attack: 25,
        }
    }

    pub fn is_alive(&self) -> bool {
        self.hp > 0
    }

    pub fn take_damage(&mut self, amount: u32) {
        self.hp = self.hp.saturating_sub(amount);
    }

}