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
    let mut last_feedback = String::from(
        "DARKEST CRYPT: Descend into the ruins, survive the encroaching darkness, and slay the Crimson Count.",
    );
    let mut show_help = true;

    while game.status == GameStatus::Running {
        ui::clear_screen();
        render_status(&game);

        if show_help {
            print_help();
            show_help = false;
        }

        if !last_feedback.is_empty() {
            println!("\n>> {}", last_feedback);
        }

        match read_command() {
            Ok(Command::Help) => {
                show_help = true;
                last_feedback.clear();
            }
            Ok(cmd) => {
                last_feedback = game.process_command(cmd);
            }
            Err(err_msg) => {
                last_feedback = format!("[!] {}", err_msg);
            }
        }
    }

    ui::clear_screen();
    println!("============================================================");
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