# Darkest Crypt

A turn-based terminal dungeon crawler written in Rust, Descend into a cursed manor as a Crusader, manage your dwindling torchlight and rising stress, scavenge rooms for supplies, and slay the Crimson Count before darkness or madness claims you.

## Features

- **Exploration & Searching:** Rooms contain hidden details and supplies. Use `look` (`l`) to inspect your surroundings before items on the ground become visible and collectable.

- **Torchlight & Stress Mechanics:** Moving between rooms drains torchlight (`-15` per move). Low torchlight (`< 50`) increases Stress (`+5`), and pitch darkness (`0`) inflicts severe Stress (`+15`). Reaching `100` Stress afflicts the Crusader (`+25%` incoming damage), while `300` Stress causes a fatal Heart Attack.

- **Tactical Turn-Based Combat:** Face Skeletons, a Ghoul, and the Vampire boss using `smite` (full damage), `cry` (50% damage and `-15` Stress), `guard` (halves incoming damage for 1 turn), or mid-combat item usage (at the cost of an enemy retaliation).

- **Progression & Keys:** Find weapons like the *Templar Greatsword* (`+8 DMG`) to boost attack power and locate the *Crimson Key* to unlock the final sanctum.

## Project Structure

src/ <br>
├── main.rs      # Entry point and main game loop <br>
├── game.rs      # Game state, command execution, movement, and win/loss evaluation <br>
├── ui.rs        # Terminal rendering, ANSI screen clearing, and input parsing <br>
├── world.rs     # Map layout, rooms, exits, torchlight tracking, and room search state <br>
├── player.rs    # Crusader stats, inventory, stress thresholds, and damage calculation <br>
├── monster.rs   # Enemy definitions (Skeleton, Ghoul, Vampire) <br>
├── item.rs      # Item types (Bandage, Laudanum, Torch, Weapon, Key) <br>
└── combat.rs    # Turn-based combat resolution and affliction multipliers <br>


## Build and run:
Preq: rustc and cargo
cargo run

## License
**MIT License — Created by Terra88 (Tero.H)**

AI Usage & What I Learned

I used an AI assistant as an architectural mentor while designing and structuring this project. 

Key Takeaways:

Designing data ownership up front—especially keeping Player and World separate rather than storing self-referential &mut Room pointers—makes Rust's borrow checker straightforward to work with.

Using saturating_sub for unsigned integer health/stress math and exhaustive match expressions on data-carrying enums (Command, ItemKind, GameStatus) eliminates runtime crashes on edge cases and invalid user input.
