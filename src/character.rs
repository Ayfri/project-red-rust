use std::fmt;
use std::time::Duration;

use crate::health::Health;
use crate::inventory::Inventory;
use crate::item::{CATALOG, Effect, Item, POISON_DAMAGE, POISON_SECONDS, Recipe, Slot, Spell};
use crate::save::{Reader, Writer};
use crate::style::{Paint, Painted, Role, coins};
use crate::ui::{self, Hud, log};

const MAX_MANA: u16 = 30;
const HEALTH_PER_LEVEL: u16 = 10;
const ATTACK_PER_LEVEL: u16 = 2;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Class {
	Human,
	Elf,
	Dwarf,
}

impl Class {
	pub const ALL: [Self; 3] = [Self::Human, Self::Elf, Self::Dwarf];

	pub fn name(self) -> Painted<String> {
		format!("{self:?}").paint(Role::Hero)
	}

	pub fn max_health(self) -> u16 {
		match self {
			Self::Human => 100,
			Self::Elf => 80,
			Self::Dwarf => 120,
		}
	}

	pub fn initiative(self) -> u16 {
		match self {
			Self::Human => 10,
			Self::Elf => 15,
			Self::Dwarf => 5,
		}
	}
}

impl fmt::Display for Class {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		let health = self.max_health().paint(Role::Number);
		write!(f, "{} ({health} HP, initiative {})", self.name(), self.initiative().paint(Role::Number))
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
		let name = |slot: Option<Item>| slot.map_or_else(|| "empty".paint(Role::Muted), |item| item.name());
		writeln!(f, "- Head: {}", name(self.head))?;
		writeln!(f, "- Torso: {}", name(self.torso))?;
		writeln!(f, "- Feet: {}", name(self.feet))
	}
}

fn wearable() -> Vec<Option<Item>> {
	std::iter::once(None).chain(CATALOG.map(Some)).collect()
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
	mana: u16,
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
			mana: MAX_MANA,
			max_experience: 100,
			name,
			skills: vec![Spell::Punch],
		}
	}

	pub fn encode(&self, writer: &mut Writer) {
		writer.text(&self.name);
		writer.one_of(&Class::ALL, &self.class);
		for number in [self.level, self.experience, self.gold, self.health.current(), self.health.max()] {
			writer.number(number);
		}
		writer.byte(u8::from(self.skills.contains(&Spell::Fireball)));
		self.inventory.encode(writer);
		for worn in [self.equipment.head, self.equipment.torso, self.equipment.feet] {
			writer.one_of(&wearable(), &worn);
		}
	}

	pub fn decode(reader: &mut Reader<'_>) -> Option<Self> {
		let name = reader.text()?;
		let class = reader.one_of(&Class::ALL)?;
		let level = reader.number()?;
		let experience = reader.number()?;
		let gold = reader.number()?;
		let health = Health::new(reader.number()?, reader.number()?);
		let mut skills = vec![Spell::Punch];
		if reader.byte()? == 1 {
			skills.push(Spell::Fireball);
		}
		let inventory = Inventory::decode(reader)?;
		let wearable = wearable();
		let head = reader.one_of(&wearable)?;
		let torso = reader.one_of(&wearable)?;
		let feet = reader.one_of(&wearable)?;
		Some(Self {
			class,
			deaths: 0,
			equipment: Equipment { feet, head, torso },
			experience,
			gold,
			health,
			inventory,
			level,
			mana: MAX_MANA,
			max_experience: 50 + 50 * level,
			name,
			skills,
		})
	}

	pub fn name(&self) -> Painted<&str> {
		self.name.as_str().paint(Role::Hero)
	}

	pub fn class(&self) -> Class {
		self.class
	}

	pub fn health(&self) -> Health {
		self.health
	}

	pub fn mana(&self) -> Painted<String> {
		format!("{}/{MAX_MANA}", self.mana).paint(Role::Mana)
	}

	pub fn status(&self) -> String {
		let level = self.level.paint(Role::Number);
		format!("{} lv.{level} | HP {} | mana {} | {}", self.name(), self.health, self.mana(), coins(self.gold))
	}

	pub fn show_hud(&self) {
		ui::hud(&Hud {
			gold: self.gold,
			health: self.health,
			level: self.level,
			mana: self.mana,
			max_mana: MAX_MANA,
			title: format!("{} the {}", self.name(), self.class.name()),
		});
	}

	pub fn skills(&self) -> &[Spell] {
		&self.skills
	}

	pub fn attack_damage(&self) -> u16 {
		3 + ATTACK_PER_LEVEL * self.level
	}

	pub fn cast(&mut self, spell: Spell) -> bool {
		let Some(rest) = self.mana.checked_sub(spell.mana_cost()) else {
			log!("{} for {spell}.", "Not enough mana".paint(Role::Bad));
			return false;
		};
		self.mana = rest;
		true
	}

	pub fn rest(&mut self) {
		self.mana = MAX_MANA;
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

	pub fn earn(&mut self, amount: u16) {
		self.gold += amount;
		log!("You get {}.", coins(amount));
	}

	pub fn loot(&mut self, item: Item) {
		if self.inventory.is_full() {
			log!("{} for the {} it dropped.", "No room".paint(Role::Bad), item.name());
		} else {
			self.inventory.add(item);
			log!("You pick up: {}", item.name());
		}
	}

	pub fn gain_experience(&mut self, amount: u16) {
		log!("You gain {} XP.", amount.paint(Role::Number));
		self.experience += amount;
		while let Some(excess) = self.experience.checked_sub(self.max_experience) {
			self.experience = excess;
			self.level += 1;
			self.max_experience += 50;
			self.health.swap_bonus(0, HEALTH_PER_LEVEL);
			self.health.refill();
			self.rest();
			log!("{} You are now level {}.", "Level up!".paint(Role::Good), self.level.paint(Role::Number));
			log!(
				"Max HP {}, attack {}, health and mana restored.",
				format!("+{HEALTH_PER_LEVEL}").paint(Role::Good),
				format!("+{ATTACK_PER_LEVEL}").paint(Role::Number)
			);
		}
	}

	pub fn take_damage(&mut self, damage: u16) {
		let before = self.health;
		self.health.damage(damage);
		ui::hero_health(before, self.health);
		if self.health.is_empty() {
			self.deaths += 1;
			self.health.revive();
			log!("{} You come back to life.", "You died!".paint(Role::Bad));
			ui::hero_health(Health::new(0, self.health.max()), self.health);
		}
	}

	pub fn buy(&mut self, item: Item) {
		let is_upgrade = item.effect() == Some(Effect::UpgradeInventory);
		if is_upgrade && !self.inventory.can_grow() {
			log!("{}", "Your inventory cannot grow any further.".paint(Role::Bad));
		} else if !is_upgrade && self.inventory.is_full() {
			let limit = self.inventory.limit().paint(Role::Number);
			log!("{} ({limit} items).", "Your inventory is full".paint(Role::Bad));
		} else if !self.pay(item.price()) {
			log!("{}", "Not enough gold.".paint(Role::Bad));
		} else if is_upgrade {
			self.inventory.grow();
			log!("Your inventory now holds {} items.", self.inventory.limit().paint(Role::Number));
		} else {
			self.inventory.add(item);
			log!("You got: {}", item.name());
		}
	}

	pub fn craft(&mut self, recipe: &Recipe) {
		let missing = recipe.materials.iter().find(|&&(item, needed)| self.inventory.count(item) < needed);
		if let Some(&(item, needed)) = missing {
			log!(
				"{} {}: you have {}, you need {}.",
				"Not enough".paint(Role::Bad),
				item.name(),
				self.inventory.count(item).paint(Role::Number),
				needed.paint(Role::Number)
			);
		} else if self.pay(recipe.result.price()) {
			for &(item, needed) in recipe.materials {
				for _ in 0..needed {
					self.inventory.remove(item);
				}
			}
			self.inventory.add(recipe.result);
			log!("You crafted: {}", recipe.result.name());
		} else {
			log!("{}", "Not enough gold to pay the blacksmith.".paint(Role::Bad));
		}
	}

	pub fn use_item(&mut self, item: Item) -> bool {
		match item.effect() {
			Some(Effect::Heal(_)) if self.health.is_full() => {
				log!("{}", "You are already at full health.".paint(Role::Bad));
				return false;
			}
			Some(Effect::Heal(amount)) => self.drink_health_potion(item, amount),
			Some(Effect::Poison) => self.drink_poison(item),
			Some(Effect::RestoreMana(_)) if self.mana == MAX_MANA => {
				log!("{}", "Your mana is already full.".paint(Role::Bad));
				return false;
			}
			Some(Effect::RestoreMana(amount)) => {
				log!("You use {}.", item.name());
				self.mana = (self.mana + amount).min(MAX_MANA);
				log!("Mana: {}", self.mana());
			}
			Some(Effect::LearnSpell(spell)) if self.skills.contains(&spell) => {
				log!("{} {spell}.", "You already know".paint(Role::Bad));
				return false;
			}
			Some(Effect::LearnSpell(spell)) => {
				self.skills.push(spell);
				log!("You learned {spell}.");
			}
			Some(Effect::Wear(slot, _)) => self.equip(item, slot),
			Some(Effect::UpgradeInventory) | None => {
				log!("{} is a crafting material: take it to the blacksmith.", item.name());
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
		log!("You use {}.", potion.name());
		let before = self.health;
		self.health.heal(amount);
		ui::hero_health(before, self.health);
	}

	fn drink_poison(&mut self, potion: Item) {
		log!("You use {}.", potion.name());
		for _ in 0..POISON_SECONDS {
			ui::pause(Duration::from_secs(1));
			self.take_damage(POISON_DAMAGE);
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
		log!("You equipped {}. Health: {}", item.name(), self.health);
	}
}

impl fmt::Display for Character {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		writeln!(f, "\nName: {} ({}) lv.{}", self.name(), self.class.name(), self.level.paint(Role::Number))?;
		writeln!(f, "Health: {}", self.health)?;
		writeln!(f, "Mana: {}", self.mana())?;
		writeln!(f, "Attack: {}", self.attack_damage().paint(Role::Number))?;
		writeln!(f, "XP: {}", format!("{}/{}", self.experience, self.max_experience).paint(Role::Number))?;
		writeln!(f, "Initiative: {}", self.initiative().paint(Role::Number))?;
		let skills: Vec<String> = self.skills.iter().map(Spell::to_string).collect();
		writeln!(f, "Skills: {}", skills.join(", "))?;
		writeln!(f, "Gold: {}", self.gold.paint(Role::Gold))?;
		write!(f, "{}:\n{}", "Equipment".paint(Role::Title), self.equipment)?;
		write!(f, "{}", self.inventory)
	}
}
