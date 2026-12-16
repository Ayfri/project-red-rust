use std::fmt;

use crate::style::{Paint, Role};

#[derive(Debug, Clone, Copy)]
pub struct Health {
	current: u16,
	max: u16,
}

impl Health {
	pub fn new(current: u16, max: u16) -> Self {
		Self { current, max }
	}

	pub fn full(max: u16) -> Self {
		Self::new(max, max)
	}

	pub fn current(self) -> u16 {
		self.current
	}

	pub fn max(self) -> u16 {
		self.max
	}

	pub fn role(self) -> Role {
		if self.current * 2 > self.max {
			Role::Good
		} else if self.current * 4 > self.max {
			Role::Warning
		} else {
			Role::Bad
		}
	}

	pub fn is_empty(self) -> bool {
		self.current == 0
	}

	pub fn is_full(self) -> bool {
		self.current == self.max
	}

	pub fn refill(&mut self) {
		self.current = self.max;
	}

	pub fn heal(&mut self, amount: u16) {
		self.current = (self.current + amount).min(self.max);
	}

	pub fn damage(&mut self, amount: u16) {
		self.current = self.current.saturating_sub(amount);
	}

	pub fn revive(&mut self) {
		self.current = self.max / 2;
	}

	pub fn swap_bonus(&mut self, removed: u16, added: u16) {
		self.max = self.max + added - removed;
		self.current = self.current.min(self.max);
	}
}

impl fmt::Display for Health {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		write!(f, "{}", format!("{}/{}", self.current, self.max).paint(self.role()))
	}
}
