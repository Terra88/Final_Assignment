mod item;
mod monster;
mod player;

//mod world;
//mod combat;
//mod game;
//mod ui;

fn main() {
    let p = player::Player::new_crusader();
    println!("{} initialized: {} HP, {} Base DMG", p.name, p.hp, p.total_damage());
}
