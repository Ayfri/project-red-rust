#![allow(clippy::print_stdout, reason = "this module owns the terminal")]

use std::fmt::Display;
use std::io::{Write, stdin, stdout};
use std::thread;
use std::time::Duration;

use crate::health::Health;
use crate::style::{Paint, Role};

mod animation;

pub use animation::{flicker, reveal, typewrite as narrate};

macro_rules! log {
	($($argument:tt)*) => {
		$crate::ui::print(&format!($($argument)*))
	};
}
pub(crate) use log;

pub type Sprite = [[&'static str; 4]; 2];

#[expect(dead_code, reason = "read by the graphical screen added next")]
#[derive(Debug, Clone, Copy)]
pub struct Foe {
	pub health: Health,
	pub name: &'static str,
	pub sprite: &'static Sprite,
}

#[expect(dead_code, reason = "read by the graphical screen added next")]
#[derive(Debug, Clone)]
pub struct Hud {
	pub gold: u16,
	pub health: Health,
	pub level: u16,
	pub mana: u16,
	pub max_mana: u16,
	pub title: String,
}

#[derive(Debug, Clone, Copy)]
pub enum Strike {
	Claw,
	Heavy,
	Hero,
}

pub fn print(line: &str) {
	println!("{line}");
}

pub fn status(line: &str) {
	println!("\n{line}");
}

pub fn sheet(text: &str) {
	println!("{text}");
}

pub const fn hud(_hud: &Hud) {}

pub const fn duel_start(_foe: Foe) {}

pub const fn duel_end() {}

pub fn hero_health(before: Health, after: Health) {
	animation::health_change(&"Health:", before, after);
}

pub fn foe_health(label: &impl Display, before: Health, after: Health) {
	animation::health_change(label, before, after);
}

pub fn strike(strike: Strike) {
	match strike {
		Strike::Claw => animation::projectile(&"<=".paint(Role::Monster), true),
		Strike::Heavy => animation::projectile(&"<<<<".paint(Role::Monster), true),
		Strike::Hero => animation::projectile(&"=>".paint(Role::Hero), false),
	}
}

pub fn pause(duration: Duration) {
	thread::sleep(duration);
}

pub fn clear() {
	print!("\x1B[2J\x1B[1;1H");
	stdout().flush().expect("cannot write to the terminal");
}

pub fn read_line(prompt: &str) -> String {
	println!("{prompt}");
	input()
}

fn input() -> String {
	let mut line = String::new();
	if stdin().read_line(&mut line).expect("cannot read from the terminal") == 0 {
		std::process::exit(0);
	}
	line.trim().to_owned()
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

pub fn choose_or_back(entries: &[impl Display]) -> Option<usize> {
	let mut choices: Vec<String> = entries.iter().map(ToString::to_string).collect();
	choices.push("Back".to_owned());
	Some(choose(&choices)).filter(|&index| index < entries.len())
}

pub fn decide(choices: &[impl Display]) -> usize {
	choose(choices)
}
