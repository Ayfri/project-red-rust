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
	let (merchant, blacksmith) = (MERCHANT.paint(Role::Npc), BLACKSMITH.paint(Role::Npc));
	println!();
	say(ELDER, &format!("Welcome, {} the {}.", character.name(), character.class().name()));
	say(
		ELDER,
		&format!("Last night someone stole the Red Ember, the coal that has fed {blacksmith}'s forge for a century."),
	);
	say(ELDER, &format!("{merchant} sells supplies, {blacksmith} works the forge. Train first if you like."));
	say(ELDER, "Pick Adventure when you are ready to follow the trail.");
}
