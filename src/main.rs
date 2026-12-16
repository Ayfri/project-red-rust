use crate::menus::Action;
use crate::style::{Paint, Role};
use crate::terminal::{choose, clear_screen};

mod character;
mod fight;
mod health;
mod inventory;
mod item;
mod menus;
mod monster;
mod style;
mod terminal;

fn main() {
	println!("{}", "Welcome to Project Red!".paint(Role::Title));

	if choose(&["Start", "Quit"]) == 0 {
		clear_screen();
		let mut character = menus::create_character();

		loop {
			match Action::ALL[choose(&Action::ALL)] {
				Action::CharacterInfo => println!("{character}"),
				Action::Inventory => menus::inventory(&mut character),
				Action::Merchant => menus::merchant(&mut character),
				Action::Blacksmith => menus::blacksmith(&mut character),
				Action::Training => fight::training_fight(&mut character),
				Action::Quit => break,
			}
		}
	}

	println!("Goodbye!");
}
