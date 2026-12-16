#[derive(Debug, Clone, PartialEq)]
pub struct Item {
	name: &'static str,
	price: u16,
}

impl Item {
	pub const fn get_name(&self) -> &'static str {
		self.name
	}

	pub const fn get_price(&self) -> u16 {
		self.price
	}

	pub fn display(&self) -> String {
		format!("{}: {}g", self.name, self.price)
	}
}

pub static HEALTH_POTION: Item = Item {
	name: "Health Potion",
	price: 100,
};

pub static POISON_POTION: Item = Item {
	name: "Poison Potion",
	price: 6,
};

pub static FIREBALL_BOOK: Item = Item {
	name: "Spell Book: Fireball",
	price: 25,
};

pub static WOLF_FUR: Item = Item {
	name: "Wolf Fur",
	price: 4,
};

pub static TROLL_SKIN: Item = Item {
	name: "Troll Skin",
	price: 7,
};

pub static BOAR_LEATHER: Item = Item {
	name: "Boar Leather",
	price: 3,
};

pub static RAVEN_FEATHER: Item = Item {
	name: "Raven Feather",
	price: 1,
};