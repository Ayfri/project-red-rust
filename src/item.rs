use std::fmt;

/** Where an equipment is worn. */
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Slot {
	Head,
	Torso,
	Feet,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Item {
	/** Added to the max health while worn. */
	health_bonus: u16,
	name: &'static str,
	price: u16,
	/** `None` for anything that cannot be worn. */
	slot: Option<Slot>,
}

impl Item {
	/* `const fn` so that the constants below can call these. */
	const fn new(name: &'static str, price: u16) -> Self {
		Self {
			health_bonus: 0,
			name,
			price,
			slot: None,
		}
	}

	const fn wearable(name: &'static str, price: u16, slot: Slot, health_bonus: u16) -> Self {
		Self {
			health_bonus,
			slot: Some(slot),
			..Self::new(name, price)
		}
	}

	pub fn slot(&self) -> Option<Slot> {
		self.slot
	}

	pub fn health_bonus(&self) -> u16 {
		self.health_bonus
	}

	pub fn name(&self) -> &'static str {
		self.name
	}

	pub fn price(&self) -> u16 {
		self.price
	}
}

impl fmt::Display for Item {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		write!(f, "{}: {}g", self.name, self.price)
	}
}

/** "Wolf Fur" for one, "Wolf Fur x3" for several. */
pub fn stack_label(name: &str, count: usize) -> String {
	if count > 1 {
		format!("{name} x{count}")
	} else {
		name.to_string()
	}
}

pub const HEALTH_POTION: Item = Item::new("Health Potion", 3);
pub const POISON_POTION: Item = Item::new("Poison Potion", 6);
pub const FIREBALL_BOOK: Item = Item::new("Spell Book: Fireball", 25);
pub const WOLF_FUR: Item = Item::new("Wolf Fur", 4);
pub const TROLL_SKIN: Item = Item::new("Troll Skin", 7);
pub const BOAR_LEATHER: Item = Item::new("Boar Leather", 3);
pub const RAVEN_FEATHER: Item = Item::new("Raven Feather", 1);

/* The price of an equipment is what the blacksmith charges to craft it. */
pub const ADVENTURER_HAT: Item = Item::wearable("Adventurer's Hat", 5, Slot::Head, 10);
pub const ADVENTURER_TUNIC: Item = Item::wearable("Adventurer's Tunic", 5, Slot::Torso, 25);
pub const ADVENTURER_BOOTS: Item = Item::wearable("Adventurer's Boots", 5, Slot::Feet, 15);

pub struct Recipe {
	/** Each material with the quantity needed. */
	pub materials: &'static [(Item, usize)],
	pub result: Item,
}

impl fmt::Display for Recipe {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		let materials: Vec<String> = self.materials.iter().map(|&(item, count)| format!("{count} {}", item.name())).collect();
		write!(f, "{} ({})", self.result.name(), materials.join(", "))
	}
}

pub const RECIPES: &[Recipe] = &[
	Recipe {
		materials: &[(RAVEN_FEATHER, 1), (BOAR_LEATHER, 1)],
		result: ADVENTURER_HAT,
	},
	Recipe {
		materials: &[(WOLF_FUR, 2), (TROLL_SKIN, 1)],
		result: ADVENTURER_TUNIC,
	},
	Recipe {
		materials: &[(WOLF_FUR, 1), (BOAR_LEATHER, 1)],
		result: ADVENTURER_BOOTS,
	},
];
