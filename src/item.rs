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