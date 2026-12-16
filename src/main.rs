use crate::character::{Character, Class};
use crate::interfaces::{choose, clear_screen, input};
use crate::item::{
	BOAR_LEATHER, FIREBALL_BOOK, HEALTH_POTION, Item, POISON_POTION, RAVEN_FEATHER, TROLL_SKIN, WOLF_FUR,
};

mod character;
mod interfaces;
mod item;

const MAIN_MENU_CHOICES: [&str; 2] = ["Start", "Quit"];
const GAME_MENU_CHOICES: [&str; 3] = ["Character info", "Inventory", "Quit"];

fn create_character() -> Character {
	println!("Write your name:");
	let mut character = Character::new(input(), Class::ELF, 100, 40, 1);
	for _ in 0..3 {
		character.add_item(HEALTH_POTION.clone());
	}
	for item in [&POISON_POTION, &FIREBALL_BOOK, &WOLF_FUR, &TROLL_SKIN, &BOAR_LEATHER, &RAVEN_FEATHER] {
		character.add_item(item.clone());
	}
	character
}

fn access_inventory(character: &Character) {
	loop {
		/* Rebuilt on every turn because using an item will remove it from the inventory. */
		let inventory = character.get_inventory();
		let mut choices: Vec<&str> = inventory.iter().map(Item::get_name).collect();
		choices.push("Back");

		println!("\nInventory:");
		/* "Back" is the only choice with no item at its index. */
		let Some(item) = inventory.get(choose(&choices)) else {
			break;
		};
		println!("{} can't be used yet.", item.get_name());
	}
}

fn main() {
	println!("Welcome to Project Red!");

	if choose(&MAIN_MENU_CHOICES) == 0 {
		clear_screen();
		let character = create_character();

		loop {
			match choose(&GAME_MENU_CHOICES) {
				0 => character.display(),
				1 => access_inventory(&character),
				_ => break,
			}
		}
	}

	println!("Goodbye!");
}
