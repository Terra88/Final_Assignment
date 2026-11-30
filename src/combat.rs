// Made By: Terra88(Tero.H)
// MIT Licence
use crate::monster::{Monster, MonsterKind};
use crate::player::Player;

#[derive(Debug, Clone, Copy)]
pub enum CombatAction {
    Smite,
    InspiringCry,
    Guard,
}

pub fn execute_combat_turn(
    player: &mut Player,
    monster: &mut Monster,
    action: CombatAction,
    torch: u32,
) -> String {
    let mut log = Vec::new();
    player.guarding = false; // Reset guard at start of turn

    // 1. Player Phase
    match action {
        CombatAction::Smite => {
            let dmg = player.total_damage();
            monster.take_damage(dmg);
            log.push(format!(
                "You strike {} with Smite for {} damage!",
                monster.name, dmg
            ));
        }
        CombatAction::InspiringCry => {
            let dmg = player.total_damage() / 2;
            monster.take_damage(dmg);
            player.reduce_stress(15);
            log.push(format!(
                "You utter an Inspiring Cry! {} takes {} damage and your Stress drops by 15.",
                monster.name, dmg
            ));
        }
        CombatAction::Guard => {
            player.guarding = true;
            log.push("You raise your shield, bracing for impact (50% damage reduction).".to_string());
        }
    }

    // Check if monster died before it can retaliate
    if !monster.is_alive() {
        log.push(format!("{} collapses into dust!", monster.name));
        return log.join("\n");
    }

    // 2. Monster Retaliation Phase
    // Darkness (< 50 torch) empowers monsters by +25%
    let raw_attack = if torch < 50 {
        (monster.attack * 125) / 100
    } else {
        monster.attack
    };

    let actual_dmg = player.take_damage(raw_attack);
    let extra_dark_stress = if torch == 0 { 10 } else { 0 };
    let total_stress = monster.stress_attack + extra_dark_stress;
    player.add_stress(total_stress);

    match monster.kind {
        MonsterKind::Skeleton => {
            log.push(format!(
                "{} slashes with a rusted blade for {} HP and +{} Stress!",
                monster.name, actual_dmg, total_stress
            ));
        }
        MonsterKind::Ghoul => {
            log.push(format!(
                "{} claws you for {} HP and lets out a maddening howl (+{} Stress)!",
                monster.name, actual_dmg, total_stress
            ));
        }
        MonsterKind::Vampire => {
            monster.hp = (monster.hp + 5).min(monster.max_hp);
            log.push(format!(
                "{} drains your blood for {} HP (+{} Stress) and heals 5 HP!",
                monster.name, actual_dmg, total_stress
            ));
        }
    }

    if player.is_afflicted() {
        log.push("WARNING: Your Stress is >= 100! Affliction increases incoming damage by 25%!".to_string());
    }

    log.join("\n")
}