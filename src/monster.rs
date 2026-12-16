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
}
