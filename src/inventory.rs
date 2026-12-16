use std::fmt;

use crate::item::Item;

const STARTING_LIMIT: usize = 10;
const UPGRADE_SIZE: usize = 10;
const MAX_LIMIT: usize = STARTING_LIMIT + 3 * UPGRADE_SIZE;

#[derive(Debug)]
pub struct Inventory {
	items: Vec<Item>,
	limit: usize,
}

impl Inventory {
	pub fn new() -> Self {
		Self { items: vec![], limit: STARTING_LIMIT }
	}

	pub fn limit(&self) -> usize {
		self.limit
	}

	pub fn is_full(&self) -> bool {
		self.items.len() >= self.limit
	}

	pub fn can_grow(&self) -> bool {
		self.limit < MAX_LIMIT
	}

	pub fn grow(&mut self) {
		self.limit += UPGRADE_SIZE;
	}

	pub fn add(&mut self, item: Item) {
		self.items.push(item);
	}

	pub fn remove(&mut self, item: Item) {
		if let Some(position) = self.items.iter().position(|&owned| owned == item) {
			self.items.remove(position);
		}
	}

	pub fn count(&self, item: Item) -> usize {
		self.items.iter().filter(|&&owned| owned == item).count()
	}

	pub fn stacks(&self) -> Vec<(Item, usize)> {
		let mut stacks: Vec<(Item, usize)> = vec![];
		for &item in &self.items {
			match stacks.iter_mut().find(|(stacked, _)| *stacked == item) {
				Some((_, count)) => *count += 1,
				None => stacks.push((item, 1)),
			}
		}
		stacks
	}
}

impl fmt::Display for Inventory {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		writeln!(f, "Inventory ({}/{}):", self.items.len(), self.limit)?;
		for (item, count) in self.stacks() {
			writeln!(f, "- {}", stack_label(&item.to_string(), count))?;
		}
		Ok(())
	}
}

pub fn stack_label(name: &str, count: usize) -> String {
	if count > 1 { format!("{name} x{count}") } else { name.to_string() }
}
