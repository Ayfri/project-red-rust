use crate::character::{Character, Class};
use crate::interfaces::{choose, clear_screen, input};
use crate::item::{
	BOAR_LEATHER, FIREBALL_BOOK, HEALTH_POTION, Item, POISON_POTION, RAVEN_FEATHER, TROLL_SKIN, WOLF_FUR,
	stack_label,
};

mod character;
mod interfaces;
mod item;

const MAIN_MENU_CHOICES: [&str; 2] = ["Start", "Quit"];
const GAME_MENU_CHOICES: [&str; 4] = ["Character info", "Inventory", "Merchant", "Quit"];
static MERCHANT_STOCK: [&Item; 1] = [&HEALTH_POTION];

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

fn access_inventory(character: &mut Character) {
	loop {
		/* Rebuilt on every turn because using an item removes it from the inventory. */
		let stacks = character.get_stacks();
		let mut choices: Vec<String> = stacks.iter().map(|&(item, count)| stack_label(item.get_name(), count)).collect();
		choices.push("Back".to_string());

		println!("\nInventory:");
		/* "Back" is the only choice with no stack at its index. */
		let Some(&(item, _)) = stacks.get(choose(&choices)) else {
			break;
		};
		if *item == HEALTH_POTION {
			character.take_potion();
		} else {
			println!("{} can't be used yet.", item.get_name());
		}
	}
}

fn visit_merchant(character: &mut Character) {
	let mut choices: Vec<&str> = MERCHANT_STOCK.iter().map(|item| item.get_name()).collect();
	choices.push("Back");

	loop {
		println!("\nMerchant (everything is free):");
		let Some(&item) = MERCHANT_STOCK.get(choose(&choices)) else {
			break;
		};
		character.add_item(item.clone());
		println!("You got: {}", item.get_name());
	}
}

fn main() {
	println!("Welcome to Project Red!");

	if choose(&MAIN_MENU_CHOICES) == 0 {
		clear_screen();
		let mut character = create_character();

		loop {
			match choose(&GAME_MENU_CHOICES) {
				0 => character.display(),
				1 => access_inventory(&mut character),
				2 => visit_merchant(&mut character),
				_ => break,
			}
		}
	}

	println!("Goodbye!");
}
