use crate::character::Character;
use crate::menus;
use crate::monster::Monster;
use crate::terminal::choose;

const BASIC_ATTACK_DAMAGE: u16 = 5;

/** The `trainingFight` function of tasks 17 and 20: the player starts, and the fight stops at the first death. */
pub fn training_fight(character: &mut Character) {
	let mut goblin = Monster::training_goblin();
	/* A dead character comes back at once, so a death only shows in this counter. */
	let deaths = character.deaths();

	for turn in 1.. {
		println!("\n--- Turn {turn} ---");
		character_turn(character, &mut goblin);
		/* The player can die during their own turn, by drinking poison. */
		if goblin.is_dead() || character.deaths() > deaths {
			break;
		}

		goblin_pattern(&goblin, character, turn);
		if character.deaths() > deaths {
			break;
		}
	}

	if goblin.is_dead() {
		println!("You won the fight!");
	} else {
		println!("You lost the fight.");
	}
}

/** The `charTurn` function of task 19: returns once the player has attacked or used an item. */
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
				/* "Back", or an item with no effect, does not cost the turn. */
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

/** The `goblinPattern` function of task 18: a double hit every third turn. */
fn goblin_pattern(goblin: &Monster, character: &mut Character, turn: u32) {
	let damage = if turn.is_multiple_of(3) {
		goblin.attack() * 2
	} else {
		goblin.attack()
	};
	println!("{} deals {damage} damage to {}.", goblin.name(), character.name());
	character.take_damage(damage);
}
