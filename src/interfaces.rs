use std::fmt::Display;
use std::io::Write;

pub fn clear_screen() {
	print!("\x1B[2J\x1B[1;1H");
	std::io::stdout().flush().unwrap();
}

pub fn input() -> String {
	let mut line = String::new();
	if std::io::stdin().read_line(&mut line).unwrap() == 0 {
		std::process::exit(0);
	}
	line.trim().to_string()
}

/** Asks until the answer is a listed number, then returns its index in `choices`. */
pub fn choose(choices: &[impl Display]) -> usize {
	loop {
		for (i, choice) in choices.iter().enumerate() {
			println!("[{}]: {choice}", i + 1);
		}
		match input().parse::<usize>() {
			Ok(n) if (1..=choices.len()).contains(&n) => return n - 1,
			_ => println!("Invalid choice."),
		}
	}
}
