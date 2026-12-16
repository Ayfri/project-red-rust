use crate::item::{HEALTH_POTION, Item, stack_label};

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
		", self.name, self.class, self.level, self.health, self.max_health, self.get_stacks().iter()
			.map(|&(item, count)| format!("- {}", stack_label(&item.display(), count)))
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

	/** Identical items grouped with their count, in the order they first appear. */
	pub fn get_stacks(&self) -> Vec<(&Item, usize)> {
		let mut stacks: Vec<(&Item, usize)> = vec![];
		for item in &self.inventory {
			match stacks.iter_mut().find(|(stacked, _)| *stacked == item) {
				Some((_, count)) => *count += 1,
				None => stacks.push((item, 1)),
			}
		}
		stacks
	}

	pub fn take_potion(&mut self) {
		if self.remove_item(&HEALTH_POTION) {
			self.health = (self.health + 50).min(self.max_health);
			println!("Health: {}/{}", self.health, self.max_health);
		}
	}

	pub fn add_item(&mut self, item: Item) {
		self.inventory.push(item);
	}

	pub fn has_item(&self, item: &Item) -> bool {
		self.inventory.contains(item)
	}

	pub fn remove_item(&mut self, item: &Item) -> bool {
		let Some(pos) = self.inventory.iter().position(|i| i == item) else {
			return false;
		};
		self.inventory.remove(pos);
		true
	}
}