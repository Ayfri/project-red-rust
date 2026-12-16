use crate::character::Character;
use crate::menus;
use crate::monster::Monster;
use crate::terminal::choose;

const BASIC_ATTACK_DAMAGE: u16 = 5;

pub fn training_fight(character: &mut Character) {
	let mut goblin = Monster::training_goblin();
	let deaths = character.deaths();

	let player_first = character.initiative() >= goblin.initiative();

	'fight: for turn in 1.. {
		println!("\n--- Turn {turn} ---");
		for player_acts in [player_first, !player_first] {
			if player_acts {
				character_turn(character, &mut goblin);
			} else {
				goblin_pattern(&goblin, character, turn);
			}
			if goblin.is_dead() || character.deaths() > deaths {
				break 'fight;
			}
		}
	}

	if goblin.is_dead() {
		println!("You won the fight!");
		character.gain_experience(goblin.experience());
	} else {
		println!("You lost the fight.");
	}
}

fn character_turn(character: &mut Character, monster: &mut Monster) {
	loop {
		println!("Your turn, {}:", character.name());
		match choose(&["Attack", "Inventory"]) {
			0 => {
				println!(
					"{} uses Basic Attack: {BASIC_ATTACK_DAMAGE} damage to {}.",
					character.name(),
					monster.name()
				);
				monster.take_damage(BASIC_ATTACK_DAMAGE);
				println!("{monster}");
				return;
			}
			1 => {
				if let Some(item) = menus::pick_item(character)
					&& menus::use_item(character, item)
				{
					return;
				}
			}
			_ => unreachable!(),
		}
	}
}

fn goblin_pattern(goblin: &Monster, character: &mut Character, turn: u32) {
	let damage = if turn.is_multiple_of(3) {
		goblin.attack() * 2
	} else {
		goblin.attack()
	};
	println!("{} deals {damage} damage to {}.", goblin.name(), character.name());
	character.take_damage(damage);
}
