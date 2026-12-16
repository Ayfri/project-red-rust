use std::fmt;
use std::thread;
use std::time::Duration;

use crate::health::Health;
use crate::inventory::Inventory;
use crate::item::{Effect, Item, Recipe, Slot, Spell};

#[derive(Debug, Clone, Copy)]
pub enum Class {
	Human,
	Elf,
	Dwarf,
}

impl Class {
	pub const ALL: [Self; 3] = [Self::Human, Self::Elf, Self::Dwarf];

	pub fn max_health(self) -> u16 {
		match self {
			Class::Human => 100,
			Class::Elf => 80,
			Class::Dwarf => 120,
		}
	}

	pub fn initiative(self) -> u16 {
		match self {
			Class::Human => 10,
			Class::Elf => 15,
			Class::Dwarf => 5,
		}
	}
}

impl fmt::Display for Class {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		write!(f, "{self:?} ({} HP)", self.max_health())
	}
}

#[derive(Debug, Default)]
struct Equipment {
	feet: Option<Item>,
	head: Option<Item>,
	torso: Option<Item>,
}

impl fmt::Display for Equipment {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		let name = |slot: Option<Item>| slot.map_or("empty", |item| item.name());
		writeln!(f, "- Head: {}", name(self.head))?;
		writeln!(f, "- Torso: {}", name(self.torso))?;
		writeln!(f, "- Feet: {}", name(self.feet))
	}
}

#[derive(Debug)]
pub struct Character {
	class: Class,
	deaths: u16,
	equipment: Equipment,
	experience: u16,
	gold: u16,
	health: Health,
	inventory: Inventory,
	level: u16,
	max_experience: u16,
	name: String,
	skills: Vec<Spell>,
}

impl Character {
	pub fn new(name: String, class: Class) -> Self {
		let max_health = class.max_health();
		Self {
			class,
			deaths: 0,
			equipment: Equipment::default(),
			experience: 0,
			gold: 100,
			health: Health::new(max_health / 2, max_health),
			inventory: Inventory::new(),
			level: 1,
			max_experience: 100,
			name,
			skills: vec![Spell::Punch],
		}
	}

	pub fn name(&self) -> &str {
		&self.name
	}

	pub fn deaths(&self) -> u16 {
		self.deaths
	}

	pub fn gold(&self) -> u16 {
		self.gold
	}

	pub fn initiative(&self) -> u16 {
		self.class.initiative()
	}

	pub fn inventory(&self) -> &Inventory {
		&self.inventory
	}

	pub fn add_item(&mut self, item: Item) {
		self.inventory.add(item);
	}

	pub fn gain_experience(&mut self, amount: u16) {
		println!("You gain {amount} XP.");
		self.experience += amount;
		while let Some(excess) = self.experience.checked_sub(self.max_experience) {
			self.experience = excess;
			self.level += 1;
			self.max_experience += 50;
			println!("Level up! You are now level {}.", self.level);
		}
	}

	pub fn take_damage(&mut self, damage: u16) {
		self.health.damage(damage);
		println!("Health: {}", self.health);
		if self.health.is_empty() {
			self.deaths += 1;
			self.health.revive();
			println!("You died! You come back to life.\nHealth: {}", self.health);
		}
	}

	pub fn buy(&mut self, item: Item) {
		let is_upgrade = item.effect() == Some(Effect::UpgradeInventory);
		if is_upgrade && !self.inventory.can_grow() {
			println!("Your inventory cannot grow any further.");
		} else if !is_upgrade && self.inventory.is_full() {
			println!("Your inventory is full ({} items).", self.inventory.limit());
		} else if !self.pay(item.price()) {
			println!("Not enough gold.");
		} else if is_upgrade {
			self.inventory.grow();
			println!("Your inventory now holds {} items.", self.inventory.limit());
		} else {
			self.inventory.add(item);
			println!("You got: {}", item.name());
		}
	}

	pub fn craft(&mut self, recipe: &Recipe) {
		let missing = recipe.materials.iter().find(|&&(item, needed)| self.inventory.count(item) < needed);
		if let Some(&(item, needed)) = missing {
			println!("Not enough {}: you have {}, you need {needed}.", item.name(), self.inventory.count(item));
		} else if self.pay(recipe.result.price()) {
			for &(item, needed) in recipe.materials {
				for _ in 0..needed {
					self.inventory.remove(item);
				}
			}
			self.inventory.add(recipe.result);
			println!("You crafted: {}", recipe.result.name());
		} else {
			println!("Not enough gold to pay the blacksmith.");
		}
	}

	pub fn use_item(&mut self, item: Item) -> bool {
		match item.effect() {
			Some(Effect::Heal(amount)) => self.drink_health_potion(item, amount),
			Some(Effect::Poison) => self.drink_poison(item),
			Some(Effect::LearnSpell(spell)) if self.skills.contains(&spell) => {
				println!("You already know {spell}.");
				return false;
			}
			Some(Effect::LearnSpell(spell)) => {
				self.skills.push(spell);
				println!("You learned {spell}.");
			}
			Some(Effect::Wear(slot, _)) => self.equip(item, slot),
			Some(Effect::UpgradeInventory) | None => {
				println!("{} can't be used yet.", item.name());
				return false;
			}
		}
		self.inventory.remove(item);
		true
	}

	fn pay(&mut self, price: u16) -> bool {
		let Some(rest) = self.gold.checked_sub(price) else {
			return false;
		};
		self.gold = rest;
		true
	}

	fn drink_health_potion(&mut self, potion: Item, amount: u16) {
		println!("You use {}.", potion.name());
		self.health.heal(amount);
		println!("Health: {}", self.health);
	}

	fn drink_poison(&mut self, potion: Item) {
		println!("You use {}.", potion.name());
		for _ in 0..3 {
			thread::sleep(Duration::from_secs(1));
			self.take_damage(10);
		}
	}

	fn equip(&mut self, item: Item, slot: Slot) {
		let worn = match slot {
			Slot::Head => &mut self.equipment.head,
			Slot::Torso => &mut self.equipment.torso,
			Slot::Feet => &mut self.equipment.feet,
		};
		let previous = worn.replace(item);
		self.health.swap_bonus(previous.map_or(0, |old| old.health_bonus()), item.health_bonus());
		if let Some(previous) = previous {
			self.inventory.add(previous);
		}
		println!("You equipped {}. Health: {}", item.name(), self.health);
	}
}

impl fmt::Display for Character {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		writeln!(f, "\nName: {} ({:?}) lv.{}", self.name, self.class, self.level)?;
		writeln!(f, "Health: {}", self.health)?;
		writeln!(f, "XP: {}/{}", self.experience, self.max_experience)?;
		writeln!(f, "Initiative: {}", self.initiative())?;
		let skills: Vec<String> = self.skills.iter().map(Spell::to_string).collect();
		writeln!(f, "Skills: {}", skills.join(", "))?;
		writeln!(f, "Gold: {}", self.gold)?;
		write!(f, "Equipment:\n{}", self.equipment)?;
		write!(f, "{}", self.inventory)
	}
}
