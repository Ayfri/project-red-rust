use crate::character::{Character, Class};
use crate::item::{
	BOAR_LEATHER, FIREBALL_BOOK, HEALTH_POTION, Item, POISON_POTION, RAVEN_FEATHER, RECIPES, Recipe, TROLL_SKIN,
	WOLF_FUR, stack_label,
};
use crate::terminal::{choose, input};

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
const MERCHANT_STOCK: [Item; 7] = [
	HEALTH_POTION,
	POISON_POTION,
	FIREBALL_BOOK,
	WOLF_FUR,
	TROLL_SKIN,
	BOAR_LEATHER,
	RAVEN_FEATHER,
];

pub fn create_character() -> Character {
	println!("Write your name:");
	let mut character = Character::new(input(), Class::Elf, 100, 40, 1);
	for item in STARTING_ITEMS {
		character.add_item(item);
	}
	character
}

/** Lists the inventory and returns the picked item, or `None` for "Back". */
pub fn pick_item(character: &Character) -> Option<Item> {
	let stacks = character.stacks();
	let mut choices: Vec<String> = stacks.iter().map(|&(item, count)| stack_label(item.name(), count)).collect();
	choices.push("Back".to_string());

	println!("\nInventory:");
	/* "Back" is the only choice with no stack at its index. */
	stacks.get(choose(&choices)).map(|&(item, _)| *item)
}

/** Applies the effect of an item, or returns `false` if nothing happened. */
pub fn use_item(character: &mut Character, item: Item) -> bool {
	match item {
		HEALTH_POTION => character.take_potion(),
		POISON_POTION => character.take_poison(),
		FIREBALL_BOOK => return character.spell_book(),
		/* Anything with a slot is an equipment, so a new one needs no line here. */
		other => match other.slot() {
			Some(slot) => character.equip(other, slot),
			None => {
				println!("{} can't be used yet.", other.name());
				return false;
			}
		},
	}
	true
}

pub fn inventory(character: &mut Character) {
	while let Some(item) = pick_item(character) {
		use_item(character, item);
	}
}

pub fn blacksmith(character: &mut Character) {
	let mut choices: Vec<String> = RECIPES.iter().map(Recipe::to_string).collect();
	choices.push("Back".to_string());

	loop {
		println!("\nBlacksmith (5g per craft, you have {}g):", character.gold());
		let Some(recipe) = RECIPES.get(choose(&choices)) else {
			break;
		};
		character.craft(recipe);
	}
}

pub fn merchant(character: &mut Character) {
	let mut choices: Vec<String> = MERCHANT_STOCK.iter().map(Item::to_string).collect();
	choices.push("Back".to_string());

	loop {
		println!("\nMerchant (you have {}g):", character.gold());
		let Some(&item) = MERCHANT_STOCK.get(choose(&choices)) else {
			break;
		};
		character.buy(item);
	}
}
