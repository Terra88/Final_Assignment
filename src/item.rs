// Made By: Terra88(Tero.H)
// MIT Licence
#[derive(Debug, Clone)]
pub enum ItemKind {
    Weapon { bonus_dmg: u32},
    Torch { light_restore: u32},
    Laudanum { stress_relief: u32, heal: u32},
    Bandage { heal: u32},
    Key(String),
}

#[derive(Debug, Clone)]
pub struct Item {
    pub name: String,
    pub description: String,
    pub kind: ItemKind,
}

impl Item {
    pub fn new(name: &str, description: &str, kind: ItemKind) -> Self {
        Self {
            name: name.to_string(),
            description: description.to_string(),
            kind,
        }
    }
}