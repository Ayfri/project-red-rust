use crate::character::{Character, Class};
use crate::interfaces::{choose, clear_screen, input};
use crate::item::HEALTH_POTION;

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
	character
}

fn main() {
	println!("Welcome to Project Red!");

	if choose(&MAIN_MENU_CHOICES) == 0 {
		clear_screen();
		let character = create_character();

		loop {
			match choose(&GAME_MENU_CHOICES) {
				0 => character.display(),
				1 => println!("The inventory menu is not there yet."),
				_ => break,
			}
		}
	}

	println!("Goodbye!");
}
