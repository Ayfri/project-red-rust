use std::fmt::Display;
use std::io::Write;

use crate::style::{Paint, Role};

pub fn clear_screen() {
	print!("\x1B[2J\x1B[1;1H");
	std::io::stdout().flush().expect("cannot write to the terminal");
}

pub fn input() -> String {
	let mut line = String::new();
	if std::io::stdin().read_line(&mut line).expect("cannot read from the terminal") == 0 {
		std::process::exit(0);
	}
	line.trim().to_owned()
}

pub fn choose_or_back(entries: &[impl Display]) -> Option<usize> {
	let mut choices: Vec<String> = entries.iter().map(ToString::to_string).collect();
	choices.push("Back".to_owned());
	Some(choose(&choices)).filter(|&index| index < entries.len())
}

pub fn choose(choices: &[impl Display]) -> usize {
	loop {
		for (i, choice) in choices.iter().enumerate() {
			println!("{} {choice}", format!("[{}]:", i + 1).paint(Role::Muted));
		}
		match input().parse::<usize>() {
			Ok(n) if (1..=choices.len()).contains(&n) => return n - 1,
			_ => println!("{}", "Invalid choice.".paint(Role::Bad)),
		}
	}
}
