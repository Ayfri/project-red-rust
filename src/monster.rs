use std::fmt;

use crate::health::Health;
use crate::item::{BOAR_LEATHER, Item, TROLL_SKIN, WOLF_FUR};
use crate::style::{Paint, Painted, Role};
use crate::ui::{Foe, Sprite};

const GOBLIN: Sprite = [
	[r"   ,     ,   ", r"   \(o.o)/   ", r"    /|=|\    ", r"     / \     "],
	[r"   ,     ,   ", r"   \(-.-)/   ", r"    \|=|/    ", r"     / \     "],
];
const WOLF: Sprite = [
	[r"  /\___/\    ", r" ( o   o )   ", r"  \  v  /~~  ", r"   m   m     "],
	[r"  /\___/\    ", r" ( -   - )   ", r"  \  v  /~   ", r"   m   m     "],
];
const TROLL: Sprite = [
	[r"    _____    ", r"   [ o o ]   ", r" ==| ~~~ |=# ", r"    /___\    "],
	[r"    _____  # ", r"   [ o o ] | ", r" ==| ~o~ |=+ ", r"    /___\    "],
];
const RAIDER: Sprite = [
	[r"     ___   | ", r"    /o o\  | ", r"   /|###|\-+ ", r"     / \     "],
	[r"     ___  /  ", r"    /o o\/   ", r"   /|###|+   ", r"     / \     "],
];
const BETRAYER: Sprite = [
	[r"    /^\    @ ", r"   (o_o)   | ", r"   /| |\---| ", r"   /___\   | "],
	[r"    /^\    * ", r"   (-_-)   | ", r"   /| |\---| ", r"   /___\   | "],
];
const WYRM: Sprite = [
	[r"      __/\__     ", r"  <^=( @  @ )=^> ", r"     \_VVVV_/~~~ ", r"      ^^  ^^     "],
	[r"      __/\__     ", r" <^^=( @  @ )=^^>", r"     \_vvvv_/ ~~ ", r"      ^^  ^^     "],
];

pub struct Monster {
	attack: u16,
	experience: u16,
	gold: u16,
	health: Health,
	initiative: u16,
	loot: Option<Item>,
	name: &'static str,
	sprite: &'static Sprite,
}

impl Monster {
	pub fn training_goblin() -> Self {
		Self {
			attack: 5,
			experience: 40,
			gold: 8,
			health: Health::full(40),
			initiative: 10,
			loot: None,
			name: "Training Goblin",
			sprite: &GOBLIN,
		}
	}

	pub fn moss_wolf() -> Self {
		Self {
			attack: 6,
			experience: 60,
			gold: 15,
			health: Health::full(40),
			initiative: 12,
			loot: Some(WOLF_FUR),
			name: "Moss Wolf",
			sprite: &WOLF,
		}
	}

	pub fn bridge_troll() -> Self {
		Self {
			attack: 9,
			experience: 90,
			gold: 25,
			health: Health::full(80),
			initiative: 4,
			loot: Some(TROLL_SKIN),
			name: "Bridge Troll",
			sprite: &TROLL,
		}
	}

	pub fn ash_raider() -> Self {
		Self {
			attack: 9,
			experience: 100,
			gold: 30,
			health: Health::full(70),
			initiative: 9,
			loot: Some(BOAR_LEATHER),
			name: "Ash Raider",
			sprite: &RAIDER,
		}
	}

	pub fn rowan() -> Self {
		Self {
			attack: 10,
			experience: 150,
			gold: 0,
			health: Health::full(100),
			initiative: 13,
			loot: None,
			name: "Rowan the Betrayer",
			sprite: &BETRAYER,
		}
	}

	pub fn cinder_wyrm() -> Self {
		Self {
			attack: 12,
			experience: 250,
			gold: 50,
			health: Health::full(160),
			initiative: 11,
			loot: None,
			name: "Cinder Wyrm",
			sprite: &WYRM,
		}
	}

	pub fn attack(&self) -> u16 {
		self.attack
	}

	pub fn experience(&self) -> u16 {
		self.experience
	}

	pub fn health(&self) -> Health {
		self.health
	}

	pub fn gold(&self) -> u16 {
		self.gold
	}

	pub fn initiative(&self) -> u16 {
		self.initiative
	}

	pub fn loot(&self) -> Option<Item> {
		self.loot
	}

	pub fn name(&self) -> Painted<&'static str> {
		self.name.paint(Role::Monster)
	}

	pub fn foe(&self) -> Foe {
		Foe { health: self.health, name: self.name, sprite: self.sprite }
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
