use crate::terminal::{choose, clear_screen};

mod character;
mod item;
mod menus;
mod terminal;

const MAIN_MENU_CHOICES: [&str; 2] = ["Start", "Quit"];
const GAME_MENU_CHOICES: [&str; 4] = ["Character info", "Inventory", "Merchant", "Quit"];

fn main() {
	println!("Welcome to Project Red!");

	if choose(&MAIN_MENU_CHOICES) == 0 {
		clear_screen();
		let mut character = menus::create_character();

		loop {
			character.revive_if_dead();
			match choose(&GAME_MENU_CHOICES) {
				0 => println!("{character}"),
				1 => menus::inventory(&mut character),
				2 => menus::merchant(&mut character),
				3 => break,
				_ => unreachable!(),
			}
		}
	}

	println!("Goodbye!");
}
