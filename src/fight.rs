use crate::character::Character;
use crate::monster::Monster;
use crate::terminal::choose;

/** The `trainingFight` function of task 17. Neither side can hurt the other until tasks 18 and 19. */
pub fn training_fight(character: &Character) {
	let goblin = Monster::training_goblin();

	for turn in 1.. {
		println!("\n--- Turn {turn} ---\n{goblin}");

		println!("Your turn, {}:", character.name());
		if choose(&["End turn", "Flee"]) == 1 {
			break;
		}

		println!("{}'s turn: nothing happens yet.", goblin.name());
	}
}
