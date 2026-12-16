use crate::terminal::{choose, clear_screen};

mod character;
mod fight;
mod health;
mod inventory;
mod item;
mod menus;
mod monster;
mod terminal;

const MAIN_MENU_CHOICES: [&str; 2] = ["Start", "Quit"];
const GAME_MENU_CHOICES: [&str; 6] = ["Character info", "Inventory", "Merchant", "Blacksmith", "Training", "Quit"];

fn main() {
	println!("Welcome to Project Red!");

	if choose(&MAIN_MENU_CHOICES) == 0 {
		clear_screen();
		let mut character = menus::create_character();

		loop {
			match choose(&GAME_MENU_CHOICES) {
				0 => println!("{character}"),
				1 => menus::inventory(&mut character),
				2 => menus::merchant(&mut character),
				3 => menus::blacksmith(&mut character),
				4 => fight::training_fight(&mut character),
				5 => break,
				_ => unreachable!(),
			}
		}
	}

	println!("Goodbye!");
}
