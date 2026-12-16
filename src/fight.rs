use crate::character::Character;
use crate::menus;
use crate::monster::Monster;
use crate::style::{Paint, Role};
use crate::terminal::choose;

const BASIC_ATTACK_DAMAGE: u16 = 5;

pub fn training_fight(character: &mut Character) {
	fight(character, Monster::training_goblin());
}

pub fn fight(character: &mut Character, mut monster: Monster) -> bool {
	let deaths = character.deaths();
	let player_first = character.initiative() >= monster.initiative();
	announce(character, &monster, player_first);

	'fight: for turn in 1.. {
		println!("\n{}", format!("--- Turn {turn} ---").paint(Role::Title));
		for player_acts in [player_first, !player_first] {
			if player_acts {
				character_turn(character, &mut monster);
			} else {
				monster_pattern(&monster, character, turn);
			}
			if monster.is_dead() || character.deaths() > deaths {
				break 'fight;
			}
		}
	}

	if monster.is_dead() {
		println!("{}", "You won the fight!".paint(Role::Good));
		character.gain_experience(monster.experience());
	} else {
		println!("{}", "You lost the fight.".paint(Role::Bad));
	}
	monster.is_dead()
}

fn announce(character: &Character, monster: &Monster, player_first: bool) {
	println!("\n{} appears!", monster.name());
	println!("{monster}, attack {}.", monster.attack().paint(Role::Bad));
	let (mine, theirs) = (character.initiative().paint(Role::Number), monster.initiative().paint(Role::Number));
	if player_first {
		println!("You move first (initiative {mine} against {theirs}).");
	} else {
		println!("{} moves first (initiative {theirs} against {mine}).", monster.name());
	}
}

fn character_turn(character: &mut Character, monster: &mut Monster) {
	loop {
		println!("Your turn, {} (HP {}):", character.name(), character.health());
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

fn monster_pattern(monster: &Monster, character: &mut Character, turn: u32) {
	let multiplier = if turn.is_multiple_of(3) { 2 } else { 1 };
	let damage = monster.attack() * multiplier;
	println!("{} deals {} damage to {}.", monster.name(), damage.paint(Role::Bad), character.name());
	character.take_damage(damage);
	if (turn + 1).is_multiple_of(3) {
		println!("{} is gathering strength: its next hit will be doubled.", monster.name());
	}
}
