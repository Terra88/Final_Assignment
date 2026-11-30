// Made By: Terra88(Tero.H)
// MIT Licence
use std::io::{self, Write};
use crate::combat::CombatAction;
use crate::game::Game;
use crate::world::Direction;

#[derive(Debug)]
pub enum Command {
    Move(Direction),
    Look,
    Take(String),
    Use(String),
    Combat(CombatAction),
    Help,
    Quit,
}

pub fn clear_screen() {
    print!("\x1B[2J\x1B[3J\x1B[1;1H");
    let _ = io::stdout().flush();
}

pub fn read_command() -> Result<Command, String> {
    print!("\n> ");
    io::stdout().flush().map_err(|e| e.to_string())?;

    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .map_err(|e| format!("Failed to read input: {}", e))?;

    parse_command(&input)
}

pub fn parse_command(raw: &str) -> Result<Command, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err("Enter a command (type 'help' for options).".to_string());
    }

    let mut parts = trimmed.splitn(2, char::is_whitespace);
    let verb = parts.next().unwrap_or("").to_lowercase();
    let arg = parts.next().map(|s| s.trim()).unwrap_or("");

    match verb.as_str() {
        "go" | "move" => {
            if arg.is_empty() {
                return Err("Go where? (north, south, east, west)".to_string());
            }
            Direction::from_str(arg)
                .map(Command::Move)
                .ok_or_else(|| format!("Unknown direction '{}'.", arg))
        }
        "n" | "north" => Ok(Command::Move(Direction::North)),
        "s" | "south" => Ok(Command::Move(Direction::South)),
        "e" | "east" => Ok(Command::Move(Direction::East)),
        "w" | "west" => Ok(Command::Move(Direction::West)),
        "look" | "l" => Ok(Command::Look),
        "take" | "get" => {
            if arg.is_empty() {
                Err("Take what?".to_string())
            } else {
                Ok(Command::Take(arg.to_string()))
            }
        }
        "use" => {
            if arg.is_empty() {
                Err("Use what?".to_string())
            } else {
                Ok(Command::Use(arg.to_string()))
            }
        }
        "smite" | "attack" => Ok(Command::Combat(CombatAction::Smite)),
        "cry" | "inspire" => Ok(Command::Combat(CombatAction::InspiringCry)),
        "guard" | "defend" => Ok(Command::Combat(CombatAction::Guard)),
        "help" | "?" => Ok(Command::Help),
        "quit" | "exit" => Ok(Command::Quit),
        _ => Err(format!("Unknown command '{}'. Type 'help' for commands.", verb)),
    }
}

pub fn render_status(game: &Game) {
    clear_screen();
    let room = game.world.current_room();
    let p = &game.player;
    println!("\n=== DARKEST CRYPT ===\n");
    println!("=======================CHARACTER============================\n");
    println!(
        "LOCATION: {} | TORCH: {}/100{}",
        room.name,
        game.world.torch,
        if game.world.torch == 0 {
            " [PITCH BLACK!]"
        } else if game.world.torch < 50 {
            " [DIM]"
        } else {
            ""
        }
    );
    println!(
    "{}: HP {}/{} | STRESS {}/{} {} | DMG {}",
    p.name.to_uppercase(),
    p.hp,
    p.max_hp,
    p.stress,
    p.max_stress,
    if p.is_afflicted() { "[AFFLICTED +25% DMG TAKEN]" } else { "" },
    p.total_damage()
);

    if p.inventory.is_empty() {
        println!("INVENTORY: (empty)");
    } else {
        let mut counts: Vec<(&str, usize)> = Vec::new();
        for item in &p.inventory {
            if let Some(entry) = counts.iter_mut().find(|(name, _)| *name == item.name) {
                entry.1 += 1;
            } else {
                counts.push((item.name.as_str(), 1));
            }
        }
        let formatted: Vec<String> = counts
            .into_iter()
            .map(|(name, count)| {
                if count > 1 {
                    format!("{} x{}", name, count)
                } else {
                    name.to_string()
                }
            })
            .collect();
        println!("INVENTORY: {}", formatted.join(", "));
    }

    println!("\n-------------------------AREA-------------------------------\nStory:");
    println!("{}", room.description);
    if let Some(m) = &room.monster {
        if m.is_alive() {
            println!("{} blocks your path - you must defeat it to proceed!", m.name);
        }
    }

    // Exits
    let mut exit_names: Vec<&str> = room.exits.keys().map(|d| d.label()).collect();
    exit_names.sort_unstable();
    println!("\nExits: {}\n", exit_names.join(", "));

    // Items on ground
    if room.searched && !room.items.is_empty() {
        let item_list: Vec<String> = room
            .items
            .iter()
            .map(|i| format!("{} ({})", i.name, i.description))
            .collect();
        println!("Items here:\n{}\n", item_list.join(",\n"));
    }

    // Monster presence
    if let Some(m) = &room.monster {
        if m.is_alive() {
            println!("\n-------------------------COMBAT-------------------------------\n");
            println!(
                "HOSTILE: {} [HP: {}/{} | ATK: {} | STRESS: +{}]",
                m.name, m.hp, m.max_hp, m.attack, m.stress_attack
            );
            println!("\nCOMBAT ACTIONS: smite | cry | guard | use <item>");
        } else {
            println!("The slain remains of {} lie on the stone floor.", m.name);
        }
    }
    println!("\n======================COMMANDS(help or ?)====================");
}

pub fn print_help() {
    println!(
        "\nCommands:\n  \
         help (or ?)                             - Show list of Commands\n  \
         go <north|south|east|west> (or n/s/e/w) - Move to an adjacent room\n  \
         look                                    - Inspect the current room\n  \
         take <item>                             - Pick up an item\n  \
         use <item>                              - Use a Torch, Laudanum, or Bandage\n  \
         smite                                   - Full weapon attack in combat\n  \
         cry                                     - Inspiring Cry: 50% damage + reduces Stress by 15\n  \
         guard                                   - Halve incoming damage for 1 turn\n  \
         quit                                    - Abandon the expedition"
    );
}