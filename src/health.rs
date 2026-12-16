use std::fmt;

#[derive(Debug, Clone, Copy)]
pub struct Health {
	current: u16,
	max: u16,
}

impl Health {
	pub fn new(current: u16, max: u16) -> Self {
		Self { current, max }
	}

	pub fn is_empty(&self) -> bool {
		self.current == 0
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
		write!(f, "{}/{}", self.current, self.max)
	}
}
