use std::fmt;

pub struct Monster {
	name: &'static str,
	max_health: u16,
	health: u16,
	attack: u16,
}

impl Monster {
	/** The `InitGoblin` function of task 16. */
	pub fn training_goblin() -> Self {
		let max_health = 40;
		Self {
			name: "Training Goblin",
			max_health,
			health: max_health,
			attack: 5,
		}
	}

	pub fn name(&self) -> &'static str {
		self.name
	}
}

impl fmt::Display for Monster {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		write!(f, "{}: {}/{} HP", self.name, self.health, self.max_health)
	}
}
