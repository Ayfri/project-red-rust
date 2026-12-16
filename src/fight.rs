use std::fmt::Display;

use crate::animation::{health_change, projectile};
use crate::character::Character;
use crate::item::Spell;
use crate::menus;
use crate::monster::Monster;
use crate::style::{Paint, Role};
use crate::terminal::{choose, choose_or_back};

const ALLY_DAMAGE: u16 = 6;

pub fn training_fight(character: &mut Character) {
	fight(character, Monster::training_goblin(), false);
}

pub fn fight(character: &mut Character, mut monster: Monster, wolf_helps: bool) -> bool {
	let deaths = character.deaths();
	let player_first = character.initiative() >= monster.initiative();
	announce(character, &monster, player_first);

	'fight: for turn in 1.. {
		println!("\n{}", format!("--- Turn {turn} ---").paint(Role::Title));
		for player_acts in [player_first, !player_first] {
			if player_acts {
				character_turn(character, &mut monster);
				if wolf_helps && !monster.is_dead() {
					wolf_bite(&mut monster);
				}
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
		character.earn(monster.gold());
		if let Some(item) = monster.loot() {
			character.loot(item);
		}
	} else {
		println!("{}", "You lost the fight.".paint(Role::Bad));
	}
	character.rest();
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
		println!("Your turn, {} (HP {}, mana {}):", character.name(), character.health(), character.mana());
		let attack = format!("Attack - {} damage", character.attack_damage().paint(Role::Bad));
		match choose(&[attack.as_str(), "Inventory", "Spells"]) {
			0 => {
				strike(character, monster, "Basic Attack", character.attack_damage());
				return;
			}
			1 => {
				if let Some(item) = menus::pick_item(character)
					&& character.use_item(item)
				{
					return;
				}
			}
			_ => {
				if let Some(spell) = pick_spell(character)
					&& character.cast(spell)
				{
					strike(character, monster, spell, spell.damage());
					return;
				}
			}
		}
	}
}

fn pick_spell(character: &Character) -> Option<Spell> {
	let labels: Vec<String> = character
		.skills()
		.iter()
		.map(|spell| {
			let (damage, cost) = (spell.damage().paint(Role::Bad), spell.mana_cost().paint(Role::Mana));
			format!("{spell} - {damage} damage, {cost} mana")
		})
		.collect();

	println!("\n{}:", "Spells".paint(Role::Title));
	choose_or_back(&labels).map(|index| character.skills()[index])
}

fn strike(character: &Character, monster: &mut Monster, attack: impl Display, damage: u16) {
	let (name, target) = (character.name(), monster.name());
	println!("{name} uses {attack}: {} damage to {target}.", damage.paint(Role::Bad));
	projectile(&"=>".paint(Role::Hero), false);
	let before = monster.health();
	monster.take_damage(damage);
	health_change(&format!("{}:", monster.name()), before, monster.health());
}

fn wolf_bite(monster: &mut Monster) {
	let damage = ALLY_DAMAGE.paint(Role::Bad);
	println!("The {} bites {} for {damage} damage.", "wolf".paint(Role::Hero), monster.name());
	let before = monster.health();
	monster.take_damage(ALLY_DAMAGE);
	health_change(&format!("{}:", monster.name()), before, monster.health());
}

fn monster_pattern(monster: &Monster, character: &mut Character, turn: u32) {
	let multiplier = if turn.is_multiple_of(3) { 2 } else { 1 };
	let damage = monster.attack() * multiplier;
	println!("{} deals {} damage to {}.", monster.name(), damage.paint(Role::Bad), character.name());
	let claw = if multiplier > 1 { "<<<<" } else { "<=" };
	projectile(&claw.paint(Role::Monster), true);
	character.take_damage(damage);
	if (turn + 1).is_multiple_of(3) {
		println!("{} is gathering strength: its next hit will be doubled.", monster.name());
	}
}
