use std::fmt::{self, Display};

use crate::item::{CATALOG, Item};
use crate::save::{Reader, Writer};
use crate::style::{Paint, Role};

const STARTING_LIMIT: usize = 10;
pub const UPGRADE_SIZE: usize = 10;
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

	pub fn encode(&self, writer: &mut Writer) {
		let small = |number: usize| u8::try_from(number).expect("an inventory holds at most 40 items");
		let stacks = self.stacks();
		writer.byte(small(self.limit));
		writer.byte(small(stacks.len()));
		for (item, count) in stacks {
			writer.one_of(&CATALOG, &item);
			writer.byte(small(count));
		}
	}

	pub fn decode(reader: &mut Reader<'_>) -> Option<Self> {
		let limit = reader.byte()?.into();
		let mut items = vec![];
		for _ in 0..reader.byte()? {
			let item = reader.one_of(&CATALOG)?;
			items.extend(std::iter::repeat_n(item, reader.byte()?.into()));
		}
		Some(Self { items, limit })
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

impl Display for Inventory {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		let filling = format!("{}/{}", self.items.len(), self.limit).paint(Role::Number);
		writeln!(f, "{} ({filling}):", "Inventory".paint(Role::Title))?;
		for (item, count) in self.stacks() {
			writeln!(f, "- {}", stack_label(&item, count))?;
		}
		Ok(())
	}
}

pub fn stack_label(label: &impl Display, count: usize) -> String {
	if count > 1 { format!("{label} {}", format!("x{count}").paint(Role::Number)) } else { label.to_string() }
}
