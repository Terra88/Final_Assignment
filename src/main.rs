// Made By: Terra88(Tero.H)
// MIT Licence
mod combat;
mod game;
mod item;
mod monster;
mod player;
mod ui;
mod world;

use game::{Game, GameStatus};
use ui::{print_help, read_command, render_status, Command};

fn main() {
    let mut game = Game::new();

    println!("=== DARKEST CRYPT ===");
    println!("Descend into the ruins, survive the encroaching darkness, and slay the Crimson Count.");
    print_help();

    while game.status == GameStatus::Running {
        render_status(&game);

        match read_command() {
            Ok(Command::Help) => print_help(),
            Ok(cmd) => {
                let feedback = game.process_command(cmd);
                if !feedback.is_empty() {
                    println!("\n{}", feedback);
                }
            }
            Err(err_msg) => {
                println!("\n[!] {}", err_msg);
            }
        }
    }

    println!("\n============================================================");
    match &game.status {
        GameStatus::Won => {
            println!("VICTORY! The Crimson Count is slain, and light returns to the manor!");
        }
        GameStatus::Lost(reason) => {
            println!("DEFEAT: {}", reason);
        }
        GameStatus::Quit => {
            println!("EXPEDITION ABANDONED.");
        }
        GameStatus::Running => unreachable!(),
    }
    println!("============================================================");
}