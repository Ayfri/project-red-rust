use crate::adventure::Adventure;
use crate::menus::Action;
use crate::ui::{choose, log};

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
mod ui;

fn main() {
	story::title();

	if choose(&["Start", "Quit"]) == 0 {
		ui::clear();
		story::intro();
		let mut character = menus::create_character();
		story::welcome(&character);
		let mut adventure = Adventure::default();

		loop {
			character.show_hud();
			ui::status(&character.status());
			match Action::ALL[choose(&Action::ALL)] {
				Action::CharacterInfo => ui::sheet(&character.to_string()),
				Action::Inventory => menus::inventory(&mut character),
				Action::Merchant => menus::merchant(&mut character),
				Action::Blacksmith => menus::blacksmith(&mut character),
				Action::Training => fight::training_fight(&mut character),
				Action::Adventure => adventure.play(&mut character),
				Action::Quit => break,
			}
		}
	}

	log!("Goodbye!");
}
