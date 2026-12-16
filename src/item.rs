use std::fmt;

use crate::inventory::UPGRADE_SIZE;
use crate::style::{Paint, Painted, Role, coins};

pub const POISON_DAMAGE: u16 = 10;
pub const POISON_SECONDS: u16 = 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Slot {
	Head,
	Torso,
	Feet,
}

impl fmt::Display for Slot {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		f.write_str(match self {
			Self::Head => "head",
			Self::Torso => "torso",
			Self::Feet => "feet",
		})
	}
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Spell {
	Punch,
	Fireball,
}

impl Spell {
	pub fn damage(self) -> u16 {
		match self {
			Self::Punch => 8,
			Self::Fireball => 18,
		}
	}

	pub fn mana_cost(self) -> u16 {
		match self {
			Self::Punch => 5,
			Self::Fireball => 15,
		}
	}
}

impl fmt::Display for Spell {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		write!(f, "{}", format!("{self:?}").paint(Role::Spell))
	}
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Effect {
	Heal(u16),
	LearnSpell(Spell),
	Poison,
	RestoreMana(u16),
	UpgradeInventory,
	Wear(Slot, u16),
}

impl fmt::Display for Effect {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		match *self {
			Self::Heal(amount) => write!(f, "restores {} HP", amount.paint(Role::Number)),
			Self::LearnSpell(spell) => write!(f, "teaches {spell}"),
			Self::Poison => {
				let seconds = POISON_SECONDS.paint(Role::Number);
				write!(f, "hurts you, {} damage a second for {seconds} seconds", POISON_DAMAGE.paint(Role::Bad))
			}
			Self::RestoreMana(amount) => write!(f, "restores {} mana", amount.paint(Role::Mana)),
			Self::UpgradeInventory => write!(f, "{} inventory slots", format!("+{UPGRADE_SIZE}").paint(Role::Number)),
			Self::Wear(slot, bonus) => {
				write!(f, "{} max HP, {slot}", format!("+{bonus}").paint(Role::Good))
			}
		}
	}
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Item {
	effect: Option<Effect>,
	name: &'static str,
	price: u16,
}

impl Item {
	const fn new(name: &'static str, price: u16, effect: Option<Effect>) -> Self {
		Self { effect, name, price }
	}

	pub fn effect(&self) -> Option<Effect> {
		self.effect
	}

	pub fn description(&self) -> String {
		self.effect.map_or_else(|| "crafting material".to_owned(), |effect| effect.to_string())
	}

	pub fn health_bonus(&self) -> u16 {
		match self.effect {
			Some(Effect::Wear(_, bonus)) => bonus,
			_ => 0,
		}
	}

	pub fn name(&self) -> Painted<&'static str> {
		self.name.paint(Role::Item)
	}

	pub fn price(&self) -> u16 {
		self.price
	}
}

impl fmt::Display for Item {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		write!(f, "{}: {}", self.name(), coins(self.price))
	}
}

pub const HEALTH_POTION: Item = Item::new("Health Potion", 3, Some(Effect::Heal(50)));
pub const MANA_POTION: Item = Item::new("Mana Potion", 5, Some(Effect::RestoreMana(20)));
pub const POISON_POTION: Item = Item::new("Poison Potion", 6, Some(Effect::Poison));
pub const FIREBALL_BOOK: Item = Item::new("Spell Book: Fireball", 25, Some(Effect::LearnSpell(Spell::Fireball)));
pub const WOLF_FUR: Item = Item::new("Wolf Fur", 4, None);
pub const TROLL_SKIN: Item = Item::new("Troll Skin", 7, None);
pub const BOAR_LEATHER: Item = Item::new("Boar Leather", 3, None);
pub const RAVEN_FEATHER: Item = Item::new("Raven Feather", 1, None);
pub const INVENTORY_UPGRADE: Item = Item::new("Inventory Upgrade", 30, Some(Effect::UpgradeInventory));

pub const ADVENTURER_HAT: Item = Item::new("Adventurer's Hat", 5, Some(Effect::Wear(Slot::Head, 10)));
pub const ADVENTURER_TUNIC: Item = Item::new("Adventurer's Tunic", 5, Some(Effect::Wear(Slot::Torso, 25)));
pub const ADVENTURER_BOOTS: Item = Item::new("Adventurer's Boots", 5, Some(Effect::Wear(Slot::Feet, 15)));

pub const CATALOG: [Item; 12] = [
	HEALTH_POTION,
	MANA_POTION,
	POISON_POTION,
	FIREBALL_BOOK,
	WOLF_FUR,
	TROLL_SKIN,
	BOAR_LEATHER,
	RAVEN_FEATHER,
	INVENTORY_UPGRADE,
	ADVENTURER_HAT,
	ADVENTURER_TUNIC,
	ADVENTURER_BOOTS,
];

pub struct Recipe {
	pub materials: &'static [(Item, usize)],
	pub result: Item,
}

impl fmt::Display for Recipe {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		let materials: Vec<String> = self
			.materials
			.iter()
			.map(|&(item, count)| format!("{} {}", count.paint(Role::Number), item.name()))
			.collect();
		write!(f, "{} ({}) - {}", self.result.name(), materials.join(", "), self.result.description())
	}
}

pub const RECIPES: &[Recipe] = &[
	Recipe { materials: &[(RAVEN_FEATHER, 1), (BOAR_LEATHER, 1)], result: ADVENTURER_HAT },
	Recipe { materials: &[(WOLF_FUR, 2), (TROLL_SKIN, 1)], result: ADVENTURER_TUNIC },
	Recipe { materials: &[(WOLF_FUR, 1), (BOAR_LEATHER, 1)], result: ADVENTURER_BOOTS },
];
