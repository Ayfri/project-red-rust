use std::fmt;

pub struct Monster {
	attack: u16,
	health: u16,
	max_health: u16,
	name: &'static str,
}

impl Monster {
	/** The `InitGoblin` function of task 16. */
	pub fn training_goblin() -> Self {
		let max_health = 40;
		Self {
			attack: 5,
			health: max_health,
			max_health,
			name: "Training Goblin",
		}
	}

	pub fn attack(&self) -> u16 {
		self.attack
	}

	pub fn name(&self) -> &'static str {
		self.name
	}

	pub fn is_dead(&self) -> bool {
		self.health == 0
	}

	pub fn take_damage(&mut self, damage: u16) {
		self.health = self.health.saturating_sub(damage);
	}
}

impl fmt::Display for Monster {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		write!(f, "{}: {}/{} HP", self.name, self.health, self.max_health)
	}
}
