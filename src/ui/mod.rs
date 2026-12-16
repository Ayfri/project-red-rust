#![expect(clippy::print_stdout, reason = "the plain mode writes to the terminal")]

use std::cell::RefCell;
use std::env;
use std::fmt::Display;
use std::io::{IsTerminal, Write, stdin, stdout};
use std::thread;
use std::time::Duration;

use self::draw::{Banner, Side};
use self::tui::Tui;
use crate::health::Health;
use crate::style::{Paint, Role};

mod ansi;
mod draw;
mod tui;

macro_rules! log {
	($($argument:tt)*) => {
		$crate::ui::print(&format!($($argument)*))
	};
}
pub(crate) use log;

const BAR_WIDTH: u16 = 20;

pub type Sprite = [[&'static str; 4]; 2];

#[derive(Debug, Clone, Copy)]
pub struct Foe {
	pub health: Health,
	pub name: &'static str,
	pub sprite: &'static Sprite,
}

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

thread_local! {
	static SCREEN: RefCell<Option<Tui>> = const { RefCell::new(None) };
}

fn screen<T>(action: impl FnOnce(&mut Tui) -> T) -> Option<T> {
	SCREEN.with_borrow_mut(|screen| screen.as_mut().map(action))
}

pub fn open() {
	if env::var_os("PROJECT_RED_PLAIN").is_none() && stdin().is_terminal() && stdout().is_terminal() {
		SCREEN.set(Tui::new());
	}
}

pub fn close() {
	if SCREEN.take().is_some() {
		ratatui::restore();
	}
}

pub fn print(line: &str) {
	screen(|tui| tui.log(line)).unwrap_or_else(|| println!("{line}"));
}

pub fn status(line: &str) {
	screen(|_| ()).unwrap_or_else(|| println!("\n{line}"));
}

pub fn narrate(line: &str) {
	screen(|tui| tui.narrate(line)).unwrap_or_else(|| println!("{line}"));
}

pub fn sheet(text: &str) {
	screen(|tui| tui.sheet(text)).unwrap_or_else(|| println!("{text}"));
}

fn print_art(art: &[&str], role: Role) {
	for line in art {
		println!("{}", line.paint(role));
	}
}

pub fn banner(art: &'static [&'static str], embers: &'static [&'static str]) {
	screen(|tui| tui.view.banner = Banner { art, embers }).unwrap_or_else(|| print_art(art, Role::Bad));
}

pub fn burn(art: &'static [&'static str], embers: &'static [&'static str]) {
	screen(|tui| tui.burn(Banner { art, embers })).unwrap_or_else(|| print_art(art, Role::Warning));
}

pub fn wait() {
	screen(Tui::wait);
}

pub fn hud(hud: &Hud) {
	screen(|tui| tui.view.hud = Some(hud.clone()));
}

pub fn duel_start(foe: Foe) {
	screen(|tui| tui.duel_start(foe));
}

pub fn duel_end() {
	screen(Tui::duel_end);
}

pub fn strike(strike: Strike) {
	screen(|tui| tui.strike(strike));
}

fn health_change(side: Side, label: &impl Display, before: Health, after: Health) {
	if screen(|tui| {
		tui.health(side, before, after);
		tui.log(&format!("{label} {after}"));
	})
	.is_none()
	{
		let filled = (after.current() * BAR_WIDTH).div_ceil(after.max());
		let (full, empty) = ("█".repeat(filled.into()), "░".repeat((BAR_WIDTH - filled).into()));
		println!("{label} {} {after}", format!("[{full}{empty}]").paint(after.role()));
	}
}

pub fn hero_health(before: Health, after: Health) {
	health_change(Side::Hero, &"Health:", before, after);
}

pub fn foe_health(label: &impl Display, before: Health, after: Health) {
	health_change(Side::Foe, label, before, after);
}

pub fn pause(duration: Duration) {
	screen(|tui| tui.pause(duration)).unwrap_or_else(|| thread::sleep(duration));
}

pub fn clear() {
	screen(Tui::clear).unwrap_or_else(|| {
		print!("\x1B[2J\x1B[1;1H");
		stdout().flush().expect("cannot write to the terminal");
	});
}

fn input() -> String {
	let mut line = String::new();
	if stdin().read_line(&mut line).expect("cannot read from the terminal") == 0 {
		std::process::exit(0);
	}
	line.trim().to_owned()
}

pub fn read_line(prompt: &str, limit: usize) -> String {
	screen(|tui| tui.read_line(prompt, limit)).unwrap_or_else(|| {
		println!("{prompt}");
		input()
	})
}

fn ask(choices: &[impl Display], decision: bool) -> usize {
	let labels: Vec<String> = choices.iter().map(ToString::to_string).collect();
	if let Some(index) = screen(|tui| tui.choose(&labels, decision)) {
		return index;
	}
	loop {
		for (i, choice) in labels.iter().enumerate() {
			println!("{} {choice}", format!("[{}]:", i + 1).paint(Role::Muted));
		}
		match input().parse::<usize>() {
			Ok(n) if (1..=labels.len()).contains(&n) => return n - 1,
			_ => println!("{}", "Invalid choice.".paint(Role::Bad)),
		}
	}
}

pub fn choose(choices: &[impl Display]) -> usize {
	ask(choices, false)
}

pub fn decide(choices: &[impl Display]) -> usize {
	ask(choices, true)
}

pub fn choose_or_back(entries: &[impl Display]) -> Option<usize> {
	let mut choices: Vec<String> = entries.iter().map(ToString::to_string).collect();
	choices.push("Back".to_owned());
	Some(choose(&choices)).filter(|&index| index < entries.len())
}
