use crate::character::Character;
use crate::fight::fight;
use crate::monster::Monster;
use crate::story::{BLACKSMITH, ELDER, MERCHANT, say};
use crate::style::{Paint, Role};
use crate::terminal::choose;

struct Chapter {
	advice: (&'static str, &'static str),
	monster: fn() -> Monster,
	scene: &'static str,
	title: &'static str,
	victory: &'static str,
}

const CHAPTERS: [Chapter; 3] = [
	Chapter {
		advice: (BLACKSMITH, "A fireball hits harder than your fists. The book is for sale in the village."),
		monster: Monster::moss_wolf,
		scene: "Moss hangs from every branch. Something large is breathing behind the oaks.",
		title: "The Whispering Woods",
		victory: "The wolf's muzzle was singed. Whatever took the Ember went across the river.",
	},
	Chapter {
		advice: (MERCHANT, "Trolls are slow, so you'll move first. Slow is not the same as weak: bring potions."),
		monster: Monster::bridge_troll,
		scene: "The bridge to the mountain has lost half its planks. Its owner sits on what is left.",
		title: "The Broken Bridge",
		victory: "Soot on that club. The trail goes up, to the Ember Cavern.",
	},
	Chapter {
		advice: (BLACKSMITH, "Wear everything I can make you, fill your bag with potions, and don't waste mana."),
		monster: Monster::cinder_wyrm,
		scene: "The air shimmers. Coiled around the Red Ember, a wyrm opens one eye.",
		title: "The Ember Cavern",
		victory: "The Ember burns in the forge again. Emberfall owes you more than it can pay.",
	},
];

#[derive(Debug, Default)]
pub struct Adventure {
	chapter: usize,
}

impl Adventure {
	pub fn play(&mut self, character: &mut Character) {
		let Some(chapter) = CHAPTERS.get(self.chapter) else {
			say(ELDER, "The Ember is home. Rest, you have earned it.");
			return;
		};
		let title = format!("Chapter {}: {}", self.chapter + 1, chapter.title);
		println!("\n{}\n{}", title.paint(Role::Title), chapter.scene);
		say(chapter.advice.0, chapter.advice.1);
		if choose(&["Face it", "Not yet"]) == 1 {
			return;
		}
		if !fight(character, (chapter.monster)()) {
			say(ELDER, "You are alive, that is what counts. Heal, gear up and try again.");
			return;
		}
		say(ELDER, chapter.victory);
		self.chapter += 1;
		if self.chapter == CHAPTERS.len() {
			println!("\n{}", "The End. Thank you for playing Project Red!".paint(Role::Good));
		}
	}
}
