use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Item {
	name: &'static str,
	price: u16,
}

impl Item {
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

pub const HEALTH_POTION: Item = Item {
	name: "Health Potion",
	price: 100,
};

pub const POISON_POTION: Item = Item {
	name: "Poison Potion",
	price: 6,
};

pub const FIREBALL_BOOK: Item = Item {
	name: "Spell Book: Fireball",
	price: 25,
};

pub const WOLF_FUR: Item = Item {
	name: "Wolf Fur",
	price: 4,
};

pub const TROLL_SKIN: Item = Item {
	name: "Troll Skin",
	price: 7,
};

pub const BOAR_LEATHER: Item = Item {
	name: "Boar Leather",
	price: 3,
};

pub const RAVEN_FEATHER: Item = Item {
	name: "Raven Feather",
	price: 1,
};
