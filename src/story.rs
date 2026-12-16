use crate::character::Character;
use crate::style::{Paint, Role};

pub const ELDER: &str = "Elder Rowan";
pub const MERCHANT: &str = "Mira";
pub const BLACKSMITH: &str = "Brann";

pub fn say(speaker: &str, line: &str) {
	println!("{}: \"{line}\"", speaker.paint(Role::Npc));
}

pub fn intro() {
	println!("\nYou reach Emberfall, a quiet village at the edge of the Whispering Woods.");
	say(ELDER, "A new face. Good, we could use one. Tell me who you are.");
}

pub fn welcome(character: &Character) {
	println!();
	say(ELDER, &format!("Welcome, {} the {}.", character.name(), character.class().name()));
	say(ELDER, "Mira sells supplies, Brann works the forge, and the training goblin never says no to a fight.");
}
