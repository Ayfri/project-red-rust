use std::fmt;
use std::thread;
use std::time::Duration;

use crate::item::{Effect, Item, Recipe, Slot, Spell, stack_label};

const STARTING_INVENTORY_LIMIT: usize = 10;
const INVENTORY_UPGRADE_SIZE: usize = 10;
const MAX_INVENTORY_LIMIT: usize = STARTING_INVENTORY_LIMIT + 3 * INVENTORY_UPGRADE_SIZE;

#[derive(Debug, Clone, Copy)]
pub enum Class {
	Human,
	Elf,
	Dwarf,
}

impl Class {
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
	health: u16,
	inventory: Vec<Item>,
	inventory_limit: usize,
	level: u16,
	max_experience: u16,
	max_health: u16,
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
			health: max_health / 2,
			inventory: vec![],
			inventory_limit: STARTING_INVENTORY_LIMIT,
			level: 1,
			max_experience: 100,
			max_health,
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

	pub fn initiative(&self) -> u16 {
		self.class.initiative()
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

	pub fn gold(&self) -> u16 {
		self.gold
	}

	fn is_inventory_full(&self) -> bool {
		self.inventory.len() >= self.inventory_limit
	}

	fn pay(&mut self, price: u16) -> bool {
		let Some(rest) = self.gold.checked_sub(price) else {
			return false;
		};
		self.gold = rest;
		true
	}

	pub fn buy(&mut self, item: Item) {
		let is_upgrade = item.effect() == Some(Effect::UpgradeInventory);
		if is_upgrade && self.inventory_limit == MAX_INVENTORY_LIMIT {
			println!("Your inventory cannot grow any further.");
		} else if !is_upgrade && self.is_inventory_full() {
			println!("Your inventory is full ({} items).", self.inventory_limit);
		} else if !self.pay(item.price()) {
			println!("Not enough gold.");
		} else if is_upgrade {
			self.inventory_limit += INVENTORY_UPGRADE_SIZE;
			println!("Your inventory now holds {} items.", self.inventory_limit);
		} else {
			self.add_item(item);
			println!("You got: {}", item.name());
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
		self.remove_item(item);
		true
	}

	fn drink_health_potion(&mut self, potion: Item, amount: u16) {
		println!("You use {}.", potion.name());
		self.health = (self.health + amount).min(self.max_health);
		println!("Health: {}/{}", self.health, self.max_health);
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
		self.max_health += item.health_bonus();
		if let Some(previous) = worn.replace(item) {
			self.max_health -= previous.health_bonus();
			self.inventory.push(previous);
		}
		self.health = self.health.min(self.max_health);
		println!("You equipped {}. Health: {}/{}", item.name(), self.health, self.max_health);
	}

	pub fn craft(&mut self, recipe: &Recipe) {
		let missing = recipe.materials.iter().find(|&&(item, needed)| self.count(item) < needed);
		if let Some(&(item, needed)) = missing {
			println!("Not enough {}: you have {}, you need {needed}.", item.name(), self.count(item));
		} else if self.pay(recipe.result.price()) {
			for &(item, needed) in recipe.materials {
				for _ in 0..needed {
					self.remove_item(item);
				}
			}
			self.add_item(recipe.result);
			println!("You crafted: {}", recipe.result.name());
		} else {
			println!("Not enough gold to pay the blacksmith.");
		}
	}

	pub fn stacks(&self) -> Vec<(&Item, usize)> {
		let mut stacks: Vec<(&Item, usize)> = vec![];
		for item in &self.inventory {
			match stacks.iter_mut().find(|(stacked, _)| *stacked == item) {
				Some((_, count)) => *count += 1,
				None => stacks.push((item, 1)),
			}
		}
		stacks
	}

	pub fn take_damage(&mut self, damage: u16) {
		self.health = self.health.saturating_sub(damage);
		println!("Health: {}/{}", self.health, self.max_health);
		self.revive_if_dead();
	}

	fn revive_if_dead(&mut self) {
		if self.health == 0 {
			self.deaths += 1;
			self.health = self.max_health / 2;
			println!("You died! You come back to life.\nHealth: {}/{}", self.health, self.max_health);
		}
	}

	pub fn add_item(&mut self, item: Item) {
		self.inventory.push(item);
	}

	fn count(&self, item: Item) -> usize {
		self.inventory.iter().filter(|&&owned| owned == item).count()
	}

	fn remove_item(&mut self, item: Item) {
		if let Some(position) = self.inventory.iter().position(|&owned| owned == item) {
			self.inventory.remove(position);
		}
	}
}

impl fmt::Display for Character {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		writeln!(f, "\nName: {} ({:?}) lv.{}", self.name, self.class, self.level)?;
		writeln!(f, "Health: {}/{}", self.health, self.max_health)?;
		writeln!(f, "XP: {}/{}", self.experience, self.max_experience)?;
		writeln!(f, "Initiative: {}", self.initiative())?;
		let skills: Vec<String> = self.skills.iter().map(Spell::to_string).collect();
		writeln!(f, "Skills: {}", skills.join(", "))?;
		writeln!(f, "Gold: {}", self.gold)?;
		write!(f, "Equipment:\n{}", self.equipment)?;
		writeln!(f, "Inventory ({}/{}):", self.inventory.len(), self.inventory_limit)?;
		for (item, count) in self.stacks() {
			writeln!(f, "- {}", stack_label(&item.to_string(), count))?;
		}
		Ok(())
	}
}
