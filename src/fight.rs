use crate::character::Character;
use crate::menus;
use crate::monster::Monster;
use crate::style::{Paint, Role};
use crate::terminal::choose;

const BASIC_ATTACK_DAMAGE: u16 = 5;

pub fn training_fight(character: &mut Character) {
	let mut goblin = Monster::training_goblin();
	let deaths = character.deaths();

	let player_first = character.initiative() >= goblin.initiative();

	'fight: for turn in 1.. {
		println!("\n{}", format!("--- Turn {turn} ---").paint(Role::Title));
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
		println!("{}", "You won the fight!".paint(Role::Good));
		character.gain_experience(goblin.experience());
	} else {
		println!("{}", "You lost the fight.".paint(Role::Bad));
	}
}

fn character_turn(character: &mut Character, monster: &mut Monster) {
	loop {
		println!("Your turn, {}:", character.name());
		if choose(&["Attack", "Inventory"]) == 0 {
			let damage = BASIC_ATTACK_DAMAGE.paint(Role::Bad);
			println!("{} uses Basic Attack: {damage} damage to {}.", character.name(), monster.name());
			monster.take_damage(BASIC_ATTACK_DAMAGE);
			println!("{monster}");
			return;
		}
		if let Some(item) = menus::pick_item(character)
			&& character.use_item(item)
		{
			return;
		}
	}
}

fn goblin_pattern(goblin: &Monster, character: &mut Character, turn: u32) {
	let multiplier = if turn.is_multiple_of(3) { 2 } else { 1 };
	let damage = goblin.attack() * multiplier;
	println!("{} deals {} damage to {}.", goblin.name(), damage.paint(Role::Bad), character.name());
	character.take_damage(damage);
}
