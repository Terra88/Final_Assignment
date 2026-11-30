// Made By: Terra88(Tero.H)
// MIT Licence
use crate::combat::{execute_combat_turn, CombatAction};
use crate::item::ItemKind;
use crate::monster::MonsterKind;
use crate::player::Player;
use crate::ui::Command;
use crate::world::{Direction, World};

#[derive(Debug, PartialEq)]
pub enum GameStatus {
    Running,
    Won,
    Lost(String),
    Quit,
}

pub struct Game {
    pub player: Player,
    pub world: World,
    pub status: GameStatus,
}

impl Game {
    pub fn new() -> Self {
        Self {
            player: Player::new_crusader(),
            world: World::new(),
            status: GameStatus::Running,
        }
    }

    pub fn has_active_enemy(&self) -> bool {
        self.world
            .current_room()
            .monster
            .as_ref()
            .map(|m| m.is_alive())
            .unwrap_or(false)
    }

    pub fn process_command(&mut self, cmd: Command) -> String {
        let msg = match cmd {
            Command::Quit => {
                self.status = GameStatus::Quit;
                "You abandon the manor to the encroaching darkness.".to_string()
            }
            Command::Help => String::new(),
            Command::Look => {
                let room = self.world.current_room_mut();
                room.searched = true;
                room.look_detail.clone()
            }
            Command::Move(dir) => self.handle_move(dir),
            Command::Take(item_name) => self.handle_take(&item_name),
            Command::Use(item_name) => self.handle_use(&item_name),
            Command::Combat(action) => self.handle_combat(action),
        };

        self.evaluate_end_conditions();
        msg
    }

    fn handle_move(&mut self, dir: Direction) -> String {
        if self.has_active_enemy() {
            return "A hostile creature blocks your path! Defeat it first.".to_string();
        }

        let next_room_id = match self.world.current_room().exits.get(&dir) {
            Some(id) => id.clone(),
            None => return format!("There is no passage to the {}.", dir.label()),
        };

        // Check if target room is locked
        if let Some(required_key) = &self.world.rooms[&next_room_id].locked_by {
            let has_key = self.player.inventory.iter().any(|item| match &item.kind {
                ItemKind::Key(k) => k.eq_ignore_ascii_case(required_key),
                _ => false,
            });
            if !has_key {
                return format!("The heavy doors are sealed. Requires: {}.", required_key);
            }
        }

        self.world.current_room_id = next_room_id;
        self.world.drain_torch(15);

        let mut notes = vec![format!("You advance {} into {}.", dir.label(), self.world.current_room().name)];

        if self.world.torch == 0 {
            self.player.add_stress(15);
            notes.push("Pitch darkness claws at your sanity! (+15 Stress)".to_string());
        } else if self.world.torch < 50 {
            self.player.add_stress(5);
            notes.push("The dying torch casts terrifying shadows. (+5 Stress)".to_string());
        }

        notes.join("\n")
    }

    fn handle_take(&mut self, target: &str) -> String {
        if self.has_active_enemy() {
            return "You cannot scavenge while locked in combat!".to_string();
        }

        let room = self.world.current_room_mut();
        if !room.searched {
            return "You haven't searched this area yet. Try 'look' first.".to_string();
        }

        let pos = room
            .items
            .iter()
            .position(|i| i.name.eq_ignore_ascii_case(target));

        match pos {
            Some(idx) => {
                let item = room.items.remove(idx);
                let feedback = match &item.kind {
                    ItemKind::Weapon { bonus_dmg } => format!(
                        "You equip {}! Attack damage increased by +{}.",
                        item.name, bonus_dmg
                    ),
                    _ => format!("You picked up {}.", item.name),
                };
                self.player.inventory.push(item);
                feedback
            }
            None => format!("There is no '{}' here.", target),
        }
    }

    fn handle_use(&mut self, target: &str) -> String {
        let pos = self
            .player
            .inventory
            .iter()
            .position(|i| i.name.eq_ignore_ascii_case(target));

        let idx = match pos {
            Some(i) => i,
            None => return format!("You don't have '{}' in your inventory.", target),
        };

        // Check item kind before consuming
        let (consumed, mut msg) = match &self.player.inventory[idx].kind {
            ItemKind::Torch { light_restore } => {
                let amt = *light_restore;
                self.world.add_torch(amt);
                (true, format!("You ignite a fresh Torch. Light restored to {}/100.", self.world.torch))
            }
            ItemKind::Laudanum { stress_relief, heal } => {
                let relief = *stress_relief;
                let hp_gain = *heal;
                self.player.reduce_stress(relief);
                self.player.heal(hp_gain);
                (
                    true,
                    format!(
                        "You drink the Laudanum. Stress reduced by {} and HP restored by {}.",
                        relief, hp_gain
                    ),
                )
            }
            ItemKind::Bandage { heal } => {
                let amt = *heal;
                self.player.heal(amt);
                (true, format!("You bind your wounds. Restored {} HP.", amt))
            }
            ItemKind::Weapon { .. } => {
                (false, "Your weapon is already drawn and ready for Smite.".to_string())
            }
            ItemKind::Key(_) => {
                (false, "Keys unlock sealed doors automatically when you move toward them.".to_string())
            }
        };

        if consumed {
            self.player.inventory.remove(idx);
            // Using an item mid-combat costs your turn—monster retaliates!
            if self.has_active_enemy() {
                let torch = self.world.torch;
                if let Some(monster) = self.world.current_room_mut().monster.as_mut() {
                    let retaliation = execute_combat_turn(
                        &mut self.player,
                        monster,
                        CombatAction::Guard, // Bracing while using item
                        torch,
                    );
                    msg.push_str("\n");
                    msg.push_str(&retaliation);
                }
            }
        }

        msg
    }

    fn handle_combat(&mut self, action: CombatAction) -> String {
        if !self.has_active_enemy() {
            return "There is nothing here to fight.".to_string();
        }

        let torch = self.world.torch;
        // Split borrow: self.player and self.world are distinct fields
        if let Some(monster) = self.world.current_room_mut().monster.as_mut() {
            execute_combat_turn(&mut self.player, monster, action, torch)
        } else {
            "There is nothing here to fight.".to_string()
        }
    }

    fn evaluate_end_conditions(&mut self) {
        if self.status != GameStatus::Running {
            return;
        }

        if !self.player.is_alive() {
            if self.player.hp == 0 {
                self.status = GameStatus::Lost("Your Crusader bled out on the cold stone.".to_string());
            } else {
                self.status = GameStatus::Lost(
                    "HEART ATTACK! Stress reached 300—your mind shattered under the eldritch horror."
                        .to_string(),
                );
            }
            return;
        }

        // Win condition: Vampire boss in sanctum is defeated
        if let Some(sanctum) = self.world.rooms.get("sanctum") {
            if let Some(boss) = &sanctum.monster {
                if boss.kind == MonsterKind::Vampire && !boss.is_alive() {
                    self.status = GameStatus::Won;
                }
            }
        }
    }
}