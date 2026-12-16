use std::fmt;

use crate::character::{Character, Class};
use crate::inventory::stack_label;
use crate::item::{
	BOAR_LEATHER, FIREBALL_BOOK, HEALTH_POTION, INVENTORY_UPGRADE, Item, MANA_POTION, POISON_POTION, RAVEN_FEATHER,
	RECIPES, TROLL_SKIN, WOLF_FUR,
};
use crate::story::{BLACKSMITH, MERCHANT, say};
use crate::style::{Paint, Role, coins};
use crate::terminal::{choose, choose_or_back, input};

const STARTING_ITEMS: [Item; 9] = [
	HEALTH_POTION,
	HEALTH_POTION,
	HEALTH_POTION,
	POISON_POTION,
	FIREBALL_BOOK,
	WOLF_FUR,
	TROLL_SKIN,
	BOAR_LEATHER,
	RAVEN_FEATHER,
];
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
	Quit,
}

impl Action {
	pub const ALL: [Self; 6] =
		[Self::CharacterInfo, Self::Inventory, Self::Merchant, Self::Blacksmith, Self::Training, Self::Quit];
}

impl fmt::Display for Action {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		f.write_str(match self {
			Self::CharacterInfo => "Character info",
			Self::Inventory => "Inventory",
			Self::Merchant => "Merchant",
			Self::Blacksmith => "Blacksmith",
			Self::Training => "Training",
			Self::Quit => "Quit",
		})
	}
}

fn read_name() -> String {
	loop {
		println!("Write your name:");
		let name = input();
		let mut letters = name.chars();
		if let Some(first) = letters.next()
			&& name.chars().all(char::is_alphabetic)
		{
			return format!("{}{}", first.to_uppercase(), letters.as_str().to_lowercase());
		}
		println!("{}", "A name is made of letters only.".paint(Role::Bad));
	}
}

pub fn create_character() -> Character {
	let name = read_name();
	println!("Choose your class:");
	let mut character = Character::new(name, Class::ALL[choose(&Class::ALL)]);
	for item in STARTING_ITEMS {
		character.add_item(item);
	}
	character
}

pub fn pick_item(character: &Character) -> Option<Item> {
	let stacks = character.inventory().stacks();
	let labels: Vec<String> = stacks
		.iter()
		.map(|&(item, count)| format!("{} - {}", stack_label(&item.name(), count), item.description()))
		.collect();

	println!("\n{}:", "Inventory".paint(Role::Title));
	choose_or_back(&labels).map(|index| stacks[index].0)
}

pub fn inventory(character: &mut Character) {
	while let Some(item) = pick_item(character) {
		character.use_item(item);
	}
}

pub fn blacksmith(character: &mut Character) {
	println!();
	say(BLACKSMITH, "Bring me materials and I'll make you something that keeps you alive.");
	loop {
		let title = "Blacksmith".paint(Role::Title);
		println!("\n{title} ({} per craft, you have {}):", coins(5), coins(character.gold()));
		let Some(index) = choose_or_back(RECIPES) else {
			break;
		};
		character.craft(&RECIPES[index]);
	}
}

pub fn merchant(character: &mut Character) {
	let labels: Vec<String> = MERCHANT_STOCK.iter().map(|item| format!("{item} - {}", item.description())).collect();
	println!();
	say(MERCHANT, "Potions, leather, feathers. Coin first, questions later.");
	loop {
		println!("\n{} (you have {}):", "Merchant".paint(Role::Title), coins(character.gold()));
		let Some(index) = choose_or_back(&labels) else {
			break;
		};
		character.buy(MERCHANT_STOCK[index]);
	}
}
