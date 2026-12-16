use crate::adventure::Adventure;
use crate::menus::Action;
use crate::style::{Paint, Role};
use crate::terminal::{choose, clear_screen};

mod adventure;
mod character;
mod fight;
mod health;
mod inventory;
mod item;
mod menus;
mod monster;
mod story;
mod style;
mod terminal;

fn main() {
	println!("{}", "Welcome to Project Red!".paint(Role::Title));

	if choose(&["Start", "Quit"]) == 0 {
		clear_screen();
		story::intro();
		let mut character = menus::create_character();
		story::welcome(&character);
		let mut adventure = Adventure::default();

		loop {
			println!("\n{}", character.status());
			match Action::ALL[choose(&Action::ALL)] {
				Action::CharacterInfo => println!("{character}"),
				Action::Inventory => menus::inventory(&mut character),
				Action::Merchant => menus::merchant(&mut character),
				Action::Blacksmith => menus::blacksmith(&mut character),
				Action::Training => fight::training_fight(&mut character),
				Action::Adventure => adventure.play(&mut character),
				Action::Quit => break,
			}
		}
	}

	println!("Goodbye!");
}
