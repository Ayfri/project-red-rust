use crate::animation::{flicker, reveal, typewrite};
use crate::character::Character;
use crate::style::{Paint, Role};

pub const ELDER: &str = "Elder Rowan";
pub const MERCHANT: &str = "Mira";
pub const BLACKSMITH: &str = "Brann";

const TITLE_ART: [&str; 6] = [
	"          (  .      )",
	"       )   (  )  (     )",
	"      (  ,  )  ( . )  , (",
	"   +---------------------------+",
	"   |   P R O J E C T   R E D   |",
	"   +---------------------------+",
];
const EMBER_FRAMES: [&str; 3] =
	["        ~*^~  the ember  ~^*~", "        *^~*  the ember  *~^*", "        ^~*^  the ember  ^*~^"];

pub fn say(speaker: &str, line: &str) {
	typewrite(&format!("{}: \"{line}\"", speaker.paint(Role::Npc)));
}

pub fn title() {
	reveal(&TITLE_ART, Role::Bad);
	flicker(&EMBER_FRAMES, Role::Warning);
	println!("{}", "Welcome to Project Red!".paint(Role::Title));
}

pub fn intro() {
	typewrite("\nYou reach Emberfall, a quiet village at the edge of the Whispering Woods.");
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
