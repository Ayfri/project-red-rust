use crate::animation::{flicker, reveal, typewrite};
use crate::character::Character;
use crate::fight::fight;
use crate::item::{ADVENTURER_HAT, HEALTH_POTION, MANA_POTION, TROLL_SKIN, WOLF_FUR};
use crate::monster::Monster;
use crate::story::{BLACKSMITH, ELDER, MERCHANT, say};
use crate::style::{Paint, Role};
use crate::terminal::choose;

const SOFT_SCALES_DAMAGE: u16 = 40;
const FLAME_ART: [&str; 5] =
	["            (", "         (   )  )", "          )  ( )", "      .--(___)(__)--.", "      |_______________|"];
const FLAME_FRAMES: [&str; 3] = ["        ) ( )  (", "        ( )  ( )", "         )( ) ( )"];

#[derive(Debug, Clone, Copy, Default)]
enum Chapter {
	#[default]
	Woods,
	Bridge,
	Night,
	Gift,
	Duel,
	Heart,
	Over,
}

#[derive(Debug, Clone, Copy)]
enum Defence {
	Forge,
	Shop,
}

#[derive(Debug, Clone, Copy)]
enum RowanFate {
	Spared,
	Slain,
}

#[derive(Debug, Clone, Copy)]
enum TrollFate {
	Heard,
	Slain,
}

#[derive(Debug, Clone, Copy)]
enum WolfFate {
	Spared,
	Slain,
}

#[derive(Debug, Default)]
pub struct Adventure {
	chapter: Chapter,
	defence: Option<Defence>,
	rowan: Option<RowanFate>,
	troll: Option<TrollFate>,
	wolf: Option<WolfFate>,
}

impl Adventure {
	pub fn play(&mut self, character: &mut Character) {
		match self.chapter {
			Chapter::Woods => self.woods(character),
			Chapter::Bridge => self.bridge(character),
			Chapter::Night => self.night(character),
			Chapter::Gift => self.gift(character),
			Chapter::Duel => self.duel(character),
			Chapter::Heart => self.heart(character),
			Chapter::Over => say(MERCHANT, "That tale is told. Now come and spend your gold."),
		}
	}

	fn woods(&mut self, character: &mut Character) {
		open("Chapter 1: The Whispering Woods", "Moss hangs from every branch. Something breathes behind the oaks.");
		say(BLACKSMITH, "Drink when you're hurt. And if you can afford the spell book, fire beats fists.");
		if !confront(character, Monster::moss_wolf(), false) {
			return;
		}
		typewrite("\nThe wolf drags itself to a hollow log. Two pups stare out at you.");
		typewrite("Its muzzle is burnt. It tried to stop whoever carried the Ember through here.");
		if choose(&["Spare the wolf", "Finish it"]) == 0 {
			typewrite("You lower your weapon. The wolf watches you for a long time, then limps to its pups.");
			self.wolf = Some(WolfFate::Spared);
		} else {
			typewrite("It ends quickly. The pups do not come out again.");
			character.loot(WOLF_FUR);
			character.earn(10);
			self.wolf = Some(WolfFate::Slain);
		}
		say(ELDER, "Toward the river? Of course. Hurry, before the trail goes cold.");
		self.chapter = Chapter::Bridge;
	}

	fn bridge(&mut self, character: &mut Character) {
		open("Chapter 2: The Broken Bridge", "Half the planks are gone. Their owner sits on what is left.");
		say(MERCHANT, "Trolls are slow, so you'll move first. Slow is not weak: bring potions.");
		if !confront(character, Monster::bridge_troll(), false) {
			return;
		}
		typewrite("\nThe troll drops to one knee. \"Wait,\" it growls. \"I was paid for this.\"");
		if choose(&["Hear it out", "Finish it"]) == 0 {
			typewrite("\"An old man. Gold to stop whoever followed him. He leaned on a staff of red rowan wood.\"");
			typewrite("Plenty of people carry rowan, you tell yourself.");
			self.troll = Some(TrollFate::Heard);
		} else {
			typewrite("In its purse: thirty coins, all stamped with the seal of Emberfall.");
			character.loot(TROLL_SKIN);
			character.earn(30);
			self.troll = Some(TrollFate::Slain);
		}
		self.chapter = Chapter::Night;
	}

	fn night(&mut self, character: &mut Character) {
		open("Chapter 3: The Night of Ashes", "Shouts wake you. Men in grey cloaks are burning Emberfall.");
		typewrite("The forge and the shop are both on fire. You can only reach one.");
		let defence =
			if choose(&["Defend the forge", "Defend the shop"]) == 0 { Defence::Forge } else { Defence::Shop };
		if !confront(character, Monster::ash_raider(), false) {
			return;
		}
		match defence {
			Defence::Forge => {
				say(BLACKSMITH, "You saved my anvil, and my neck. Take this, I made it years ago.");
				character.loot(ADVENTURER_HAT);
				typewrite(&format!("Across the square, what is left of {}'s shop collapses.", npc(MERCHANT)));
			}
			Defence::Shop => {
				say(MERCHANT, "My whole stock. You saved it. Here, no charge. Don't get used to that.");
				character.loot(HEALTH_POTION);
				character.loot(HEALTH_POTION);
				character.loot(MANA_POTION);
				typewrite(&format!("Behind you, {} beats out the forge fire with a burnt arm.", npc(BLACKSMITH)));
			}
		}
		typewrite("\nOn the raider, a note: \"Keep the village busy until moonrise.\" The wax is green.");
		typewrite(&format!("Only one person in Emberfall seals with green wax, and {} is gone.", npc(ELDER)));
		self.defence = Some(defence);
		self.chapter = Chapter::Gift;
	}

	fn gift(&mut self, character: &mut Character) {
		open("Chapter 4: The Elder's Gift", "At the mouth of the Ember Cavern, the Elder waits with a clay cup.");
		say(ELDER, "You came so far, and at night. Drink. An old recipe, for courage.");
		if matches!(self.troll, Some(TrollFate::Heard)) {
			typewrite("He leans on a staff of red rowan wood. You remember the troll.");
		}
		if choose(&["Drink it", "Pour it out"]) == 0 {
			typewrite("It tastes of iron. Your knees give way.");
			character.take_damage(character.health().current() / 2);
			say(ELDER, "Trusting. That is why I chose you.");
		} else {
			typewrite("Where the drink lands, the stone smokes.");
			say(ELDER, "A pity. It would have been painless.");
		}
		say(ELDER, "Did you think I sent you to save the Ember? I sent you to clear my road.");
		say(ELDER, "The wolf, the bridge, my hired men in your village. You did it all so well.");
		typewrite("He raises the Red Ember, and his shadow stands up without him.");
		self.chapter = Chapter::Duel;
		self.duel(character);
	}

	fn duel(&mut self, character: &mut Character) {
		open("Chapter 4: The Betrayal", "The Elder stands between you and the cavern, the Ember burning in his fist.");
		if !confront(character, Monster::rowan(), false) {
			return;
		}
		typewrite("\nHis staff splits. The Ember rolls into the dark, and something vast inhales.");
		say(ELDER, "Wait. I was old and afraid to die. The Ember would have given me another century.");
		if choose(&["Show mercy", "End it"]) == 0 {
			say(ELDER, "Then hear this. Under its left wing the scales are soft. Strike there first.");
			self.rowan = Some(RowanFate::Spared);
		} else {
			typewrite("He does not get to finish his next sentence. His purse is heavy.");
			character.earn(40);
			self.rowan = Some(RowanFate::Slain);
		}
		self.chapter = Chapter::Heart;
	}

	fn heart(&mut self, character: &mut Character) {
		open("Chapter 5: The Heart of the Mountain", "Coiled around the Red Ember, the wyrm opens one eye.");
		match self.defence {
			Some(Defence::Forge) => say(BLACKSMITH, "I followed you. Wear everything I made, and keep your guard up."),
			Some(Defence::Shop) => say(MERCHANT, "I didn't come to fight. Fill your bag before you wake it."),
			None => {}
		}
		let mut wyrm = Monster::cinder_wyrm();
		if matches!(self.rowan, Some(RowanFate::Spared)) {
			typewrite("You remember where the scales are soft, and strike before it rises.");
			wyrm.take_damage(SOFT_SCALES_DAMAGE);
		}
		let wolf_helps = matches!(self.wolf, Some(WolfFate::Spared));
		if wolf_helps {
			typewrite("A grey shape slips past you: the wolf you spared, muzzle healed, teeth bare.");
		}
		if !confront(character, wyrm, wolf_helps) {
			return;
		}
		self.ending();
		self.chapter = Chapter::Over;
	}

	fn ending(&self) {
		typewrite("\nThe wyrm folds its wings and does not rise again. The Ember lies at your feet, still warm.");
		if choose(&["Return the Ember", "Keep the Ember"]) == 0 {
			reveal(&FLAME_ART, Role::Warning);
			flicker(&FLAME_FRAMES, Role::Bad);
			typewrite("The forge roars back to life. By dawn the whole village is standing around it.");
			self.epilogue();
			println!("\n{}", "Ending: The Keeper of Embers".paint(Role::Good));
		} else {
			flicker(&FLAME_FRAMES, Role::Bad);
			typewrite("The heat climbs your arm and stays there. You feel you could live for centuries.");
			typewrite("In Emberfall the forge stays cold, and soon someone sends a young hero after you.");
			println!("\n{}", "Ending: The New Thief".paint(Role::Bad));
		}
		println!("{}", "The End. Thank you for playing Project Red!".paint(Role::Title));
	}

	fn epilogue(&self) {
		match self.defence {
			Some(Defence::Forge) => typewrite(&format!("{} rebuilds the shop for free.", npc(BLACKSMITH))),
			Some(Defence::Shop) => typewrite(&format!("{} pays for the new anvil, and complains.", npc(MERCHANT))),
			None => {}
		}
		match self.wolf {
			Some(WolfFate::Spared) => typewrite("On cold nights, three wolves sleep against the forge wall."),
			Some(WolfFate::Slain) => typewrite("Some nights, you hear pups crying in the woods."),
			None => {}
		}
		match self.rowan {
			Some(RowanFate::Spared) => typewrite("The old man sweeps the forge floor, and never meets your eye."),
			Some(RowanFate::Slain) => typewrite("Nobody speaks the Elder's name again."),
			None => {}
		}
	}
}

fn npc(name: &str) -> String {
	name.paint(Role::Npc).to_string()
}

fn open(title: &str, scene: &str) {
	println!();
	typewrite(&title.paint(Role::Title).to_string());
	typewrite(scene);
}

fn confront(character: &mut Character, monster: Monster, ally: bool) -> bool {
	if choose(&["Face it", "Not yet"]) == 1 {
		return false;
	}
	let won = fight(character, monster, ally);
	if !won {
		typewrite("You wake up by the village well, bruised but alive. Heal, gear up and try again.");
	}
	won
}
