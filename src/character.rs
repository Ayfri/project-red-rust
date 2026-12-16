use crate::item::Item;

#[derive(Debug)]
pub enum Class {
	ARCHER,
	ELF,
	WARRIOR,
	WIZARD,
}

#[derive(Debug)]
pub struct Character {
	class: Class,
	health: u16,
	inventory: Vec<Item>,
	level: u16,
	max_health: u16,
	name: String,
}

impl Character {
	pub const fn new(name: String, class: Class, max_health: u16, current_health: u16, level: u16) -> Character {
		Character {
			class,
			health: current_health,
			level,
			inventory: vec![],
			max_health,
			name,
		}
	}

	pub fn display(&self) {
		println!(r"
Name: {} ({:?}) lv.{}
Health: {}/{}
Inventory:
{}
		", self.name, self.class, self.level, self.health, self.max_health, self.inventory.iter()
			.map(|i| format!("- {}", i.display()))
			.collect::<Vec<_>>()
			.join("\n")
		);
	}

	pub fn get_name(&self) -> &str {
		&self.name
	}

	pub fn get_health(&self) -> u16 {
		self.health
	}

	pub fn get_inventory(&self) -> &[Item] {
		&self.inventory
	}

	pub fn add_item(&mut self, item: Item) {
		self.inventory.push(item);
	}

	pub fn has_item(&self, item: &Item) -> bool {
		self.inventory.contains(item)
	}

	pub fn remove_item(&mut self, item: Item) -> bool {
		let Some(pos) = self.inventory.iter().position(|i| *i == item) else {
			return false;
		};
		self.inventory.remove(pos);
		true
	}
}