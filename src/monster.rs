use std::fmt;

use crate::health::Health;
use crate::style::{Paint, Painted, Role};

pub struct Monster {
	attack: u16,
	experience: u16,
	health: Health,
	initiative: u16,
	name: &'static str,
}

impl Monster {
	pub fn training_goblin() -> Self {
		Self { attack: 5, experience: 40, health: Health::new(40, 40), initiative: 10, name: "Training Goblin" }
	}

	pub fn attack(&self) -> u16 {
		self.attack
	}

	pub fn experience(&self) -> u16 {
		self.experience
	}

	pub fn initiative(&self) -> u16 {
		self.initiative
	}

	pub fn name(&self) -> Painted<&'static str> {
		self.name.paint(Role::Monster)
	}

	pub fn is_dead(&self) -> bool {
		self.health.is_empty()
	}

	pub fn take_damage(&mut self, damage: u16) {
		self.health.damage(damage);
	}
}

impl fmt::Display for Monster {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		write!(f, "{}: {} HP", self.name(), self.health)
	}
}
