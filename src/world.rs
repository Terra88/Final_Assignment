// Made By: Terra88(Tero.H)
// MIT Licence
use std::collections::HashMap;
use crate::item::{Item, ItemKind};
use crate::monster::Monster;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Direction {
    North,
    South,
    East,
    West,
}

impl Direction {
    pub fn from_str(input: &str) -> Option<Self> {
        match input.trim().to_lowercase().as_str() {
            "north" | "n" => Some(Direction::North),
            "south" | "s" => Some(Direction::South),
            "east" | "e" => Some(Direction::East),
            "west" | "w" => Some(Direction::West),
            _ => None,
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            Direction::North => "north",
            Direction::South => "south",
            Direction::East => "east",
            Direction::West => "west",
        }
    }
}

pub struct Room {
    pub name: String,
    pub description: String,
    pub look_detail: String,
    pub exits: HashMap<Direction, String>,
    pub items: Vec<Item>,
    pub monster: Option<Monster>,
    pub locked_by: Option<String>,
    pub searched: bool, 
}

pub struct World {
    pub rooms: HashMap<String, Room>,
    pub current_room_id: String,
    pub torch: u32,
}

impl World {
    pub fn new() -> Self {
        let mut rooms = HashMap::new();

        // 1. Starting Room
        let mut courtyard_exits = HashMap::new();
        courtyard_exits.insert(Direction::North, "crypt".to_string());
        rooms.insert(
            "courtyard".to_string(),
            Room {
                name: "Ruined Courtyard".to_string(),
                description: "Cold rain lashes the broken gargoyles at the Courtyard. The only passage is to the north through the Iron gates.\nThere might be something in the area, that could help with my journey, before venturing forth...".to_string(),
                look_detail: "Deep claw marks gouge the northern iron gate. Dried blood trails from the threshold into the crypt beyond.\n By the gate there are remains of a man holding Bandage\n I must tread carefully..".to_string(),
                exits: courtyard_exits,
                items: vec![Item::new(
                    "Bandage",
                    "Stops bleeding, restoring 35 HP.",
                    ItemKind::Bandage { heal: 35 },
                )],
                monster: None,
                locked_by: None,
                searched: false,
            },
        );

        // 2. Bone Crypt (First combat + branches East/West/North)
        let mut crypt_exits = HashMap::new();
        crypt_exits.insert(Direction::South, "courtyard".to_string());
        crypt_exits.insert(Direction::West, "armory".to_string());
        crypt_exits.insert(Direction::East, "reliquary".to_string());
        crypt_exits.insert(Direction::North, "sanctum".to_string());
        rooms.insert(
            "crypt".to_string(),
            Room {
                name: "Bone Crypt".to_string(),
                description: "You arrive at alcoves packed with yellowed skulls line the damp stone corridor.\n A skeleton blocks your path, you must defeat it to proceed\n".to_string(),
                look_detail: "The central passage continues north toward a heavy crimson-stained door. Cold drafts seep from side chambers to the west and east,\n Torches light both passageways, bright light might come in handy...".to_string(),
                exits: crypt_exits,
                items: vec![Item::new(
                    "Torch",
                    "Restores 40 Torchlight.",
                    ItemKind::Torch { light_restore: 40 },
                )],
                monster: Some(Monster::new_skeleton()),
                locked_by: None,
                searched: false,
            },
        );

        // 3. Guard Armory (Weapon upgrade)
        let mut armory_exits = HashMap::new();
        armory_exits.insert(Direction::East, "crypt".to_string());
        rooms.insert(
            "armory".to_string(),
            Room {
                name: "Shattered Armory".to_string(),
                description: "Rusted weapon racks lie overturned in the dust.\nYou might find something handy here...\n".to_string(),
                look_detail: "Most blades have rusted to dust, but an oak weapon stand in the corner holds a consecrated Templar Greatsword.".to_string(),
                exits: armory_exits,
                items: vec![Item::new(
                    "Templar Greatsword",
                    "Heavy consecrated steel (+8 DMG).",
                    ItemKind::Weapon { bonus_dmg: 8 },
                )],
                monster: None,
                locked_by: None,
                searched: false,
            },
        );

        // 4. Reliquary (Ghoul + Boss Key + Laudanum)
        let mut reliquary_exits = HashMap::new();
        reliquary_exits.insert(Direction::West, "crypt".to_string());
        rooms.insert(
            "reliquary".to_string(),
            Room {
                name: "Defiled Reliquary".to_string(),
                description: "Smashed altars reek of grave-rot and stale incense.\nA Ghoul stands guarding something of importance...\n".to_string(),
                look_detail: "Beneath a shattered stone saint, a blood-stained iron key glints beside a vial of amber Laudanum.".to_string(),
                exits: reliquary_exits,
                items: vec![
                    Item::new(
                        "Crimson Key",
                        "An iron key stained with dried blood.",
                        ItemKind::Key("Crimson Key".to_string()),
                    ),
                    Item::new(
                        "Laudanum",
                        "Calms the mind, reducing Stress by 35.",
                        ItemKind::Laudanum { stress_relief: 35 },
                    ),
                    Item::new(
                        "Bandage",
                        "Stops bleeding, restoring 35HP.",
                        ItemKind::Bandage { heal: 35 },
                    )
                ],
                monster: Some(Monster::new_ghoul()),
                locked_by: None,
                searched: false,
            },
        );

        // 5. Crimson Sanctum (Boss Room - Locked)
        let mut sanctum_exits = HashMap::new();
        sanctum_exits.insert(Direction::South, "crypt".to_string());
        rooms.insert(
            "sanctum".to_string(),
            Room {
                name: "Crimson Sanctum".to_string(),
                description: "A cathedral of black marble bathed in unnatural moonlight.\nA dark figure moves closer at you with fast pace!\nCrimson Count blocks your path, you must defeat it to proceed\n".to_string(),
                look_detail: "Shattered stained-glass windows cast crimson patterns across an obsidian altar. There is no escape except back south.".to_string(),
                exits: sanctum_exits,
                items: vec![],
                monster: Some(Monster::new_vampire()),
                locked_by: Some("Crimson Key".to_string()),
                searched: false,
            },
        );

        Self {
            rooms,
            current_room_id: "courtyard".to_string(),
            torch: 100,
        }
    }

    pub fn current_room(&self) -> &Room {
        self.rooms
            .get(&self.current_room_id)
            .expect("Current room ID must exist in world map")
    }

    pub fn current_room_mut(&mut self) -> &mut Room {
        self.rooms
            .get_mut(&self.current_room_id)
            .expect("Current room ID must exist in world map")
    }

    pub fn add_torch(&mut self, amount: u32) {
        self.torch = (self.torch + amount).min(100);
    }

    pub fn drain_torch(&mut self, amount: u32) {
        self.torch = self.torch.saturating_sub(amount);
    }
}