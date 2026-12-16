use std::fmt;

use crate::adventure::Adventure;
use crate::character::{Character, Class};
use crate::inventory::stack_label;
use crate::item::{
	BOAR_LEATHER, FIREBALL_BOOK, HEALTH_POTION, INVENTORY_UPGRADE, Item, MANA_POTION, POISON_POTION, RAVEN_FEATHER,
	RECIPES, TROLL_SKIN, WOLF_FUR,
};
use crate::save;
use crate::story::{self, BLACKSMITH, ELDER, MERCHANT, say};
use crate::style::{Paint, Role, coins};
use crate::ui::{self, choose, choose_or_back, decide, log};

const MAX_NAME_LENGTH: usize = 16;
const STARTING_POTIONS: usize = 3;

const MERCHANT_STOCK: [Item; 9] = [
	HEALTH_POTION,
	MANA_POTION,
	POISON_POTION,
	FIREBALL_BOOK,
	WOLF_FUR,
	TROLL_SKIN,
	BOAR_LEATHER,
	RAVEN_FEATHER,
	INVENTORY_UPGRADE,
];

#[derive(Clone, Copy)]
pub enum Action {
	CharacterInfo,
	Inventory,
	Merchant,
	Blacksmith,
	Training,
	Adventure,
	Quit,
}

impl Action {
	pub const ALL: [Self; 7] = [
		Self::CharacterInfo,
		Self::Inventory,
		Self::Merchant,
		Self::Blacksmith,
		Self::Training,
		Self::Adventure,
		Self::Quit,
	];
}

impl fmt::Display for Action {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		f.write_str(match self {
			Self::CharacterInfo => "Character info - your stats, skills and gear",
			Self::Inventory => "Inventory - drink, read or wear what you carry",
			Self::Merchant => "Merchant - buy potions, books and materials",
			Self::Blacksmith => "Blacksmith - turn materials into armour",
			Self::Training => "Training - a practice fight for gold and experience",
			Self::Adventure => "Adventure - follow the trail of the Red Ember",
			Self::Quit => "Quit - your progress is saved",
		})
	}
}

pub fn start() -> Option<(Character, Adventure)> {
	loop {
		if !save::exists() {
			return (choose(&["Start", "Quit"]) == 0).then(new_game);
		}
		match choose(&["Continue", "New game", "Quit"]) {
			0 => {
				if let Some((character, adventure)) = save::load() {
					ui::clear();
					say(ELDER, &format!("Welcome back, {}.", character.name()));
					return Some((character, adventure));
				}
				log!("{}", "The save file is damaged and cannot be loaded.".paint(Role::Bad));
			}
			1 => {
				if decide(&["Cancel", "Erase the save and start over"]) == 1 {
					return Some(new_game());
				}
			}
			_ => return None,
		}
	}
}

fn new_game() -> (Character, Adventure) {
	ui::clear();
	story::intro();
	let character = create_character();
	story::welcome(&character);
	(character, Adventure::default())
}

fn read_name() -> String {
	loop {
		let name = ui::read_line("Write your name:", MAX_NAME_LENGTH);
		let mut letters = name.chars();
		if let Some(first) = letters.next()
			&& name.chars().all(char::is_alphabetic)
			&& name.chars().count() <= MAX_NAME_LENGTH
		{
			return format!("{}{}", first.to_uppercase(), letters.as_str().to_lowercase());
		}
		let limit = MAX_NAME_LENGTH.paint(Role::Number);
		log!("{} {limit} letters.", "A name is made of letters only, up to".paint(Role::Bad));
	}
}

fn create_character() -> Character {
	let name = read_name();
	log!("Choose your class:");
	let mut character = Character::new(name, Class::ALL[choose(&Class::ALL)]);
	for _ in 0..STARTING_POTIONS {
		character.add_item(HEALTH_POTION);
	}
	character
}

pub fn pick_item(character: &Character) -> Option<Item> {
	let stacks = character.inventory().stacks();
	let labels: Vec<String> = stacks
		.iter()
		.map(|&(item, count)| format!("{} - {}", stack_label(&item.name(), count), item.description()))
		.collect();

	log!("\n{}:", "Inventory".paint(Role::Title));
	choose_or_back(&labels).map(|index| stacks[index].0)
}

pub fn inventory(character: &mut Character) {
	while let Some(item) = pick_item(character) {
		character.use_item(item);
		character.show_hud();
	}
}

pub fn blacksmith(character: &mut Character) {
	ui::print("");
	say(BLACKSMITH, "Bring me materials and I'll make you something that keeps you alive.");
	loop {
		let title = "Blacksmith".paint(Role::Title);
		character.show_hud();
		log!("\n{title} ({} per craft, you have {}):", coins(5), coins(character.gold()));
		let Some(index) = choose_or_back(RECIPES) else {
			break;
		};
		character.craft(&RECIPES[index]);
	}
}

pub fn merchant(character: &mut Character) {
	let labels: Vec<String> = MERCHANT_STOCK.iter().map(|item| format!("{item} - {}", item.description())).collect();
	ui::print("");
	say(MERCHANT, "Potions, leather, feathers. Coin first, questions later.");
	loop {
		character.show_hud();
		log!("\n{} (you have {}):", "Merchant".paint(Role::Title), coins(character.gold()));
		let Some(index) = choose_or_back(&labels) else {
			break;
		};
		character.buy(MERCHANT_STOCK[index]);
	}
}
