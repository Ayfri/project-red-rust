use std::env;
use std::fmt::Display;
use std::io::{IsTerminal, Write, stdout};
use std::sync::LazyLock;
use std::thread;
use std::time::Duration;

use crate::health::Health;
use crate::style::{Paint, Role};

const BAR_WIDTH: u16 = 20;
const TRACK_WIDTH: usize = 24;

static ENABLED: LazyLock<bool> = LazyLock::new(|| match env::var("ANIMATIONS").as_deref() {
	Ok("always") => true,
	Ok("never") => false,
	_ => stdout().is_terminal(),
});

fn wait(milliseconds: u64) {
	stdout().flush().expect("cannot write to the terminal");
	thread::sleep(Duration::from_millis(milliseconds));
}

pub fn typewrite(line: &str) {
	if !*ENABLED {
		println!("{line}");
		return;
	}
	let mut in_color_code = false;
	for character in line.chars() {
		print!("{character}");
		in_color_code = character == '\x1b' || (in_color_code && character != 'm');
		if !in_color_code {
			wait(12);
		}
	}
	println!();
}

pub fn reveal(lines: &[&str], role: Role) {
	for line in lines {
		println!("{}", line.paint(role));
		if *ENABLED {
			wait(70);
		}
	}
}

pub fn projectile(glyph: &impl Display, towards_left: bool) {
	if !*ENABLED {
		return;
	}
	for step in 0..TRACK_WIDTH {
		let column = if towards_left { TRACK_WIDTH - step } else { step };
		print!("\r{:column$}{glyph}   ", "");
		wait(14);
	}
	print!("\r{:1$}\r", "", TRACK_WIDTH + 8);
}

pub fn flicker(frames: &[&str], role: Role) {
	if !*ENABLED {
		return;
	}
	for frame in frames.iter().cycle().take(12) {
		print!("\r{}", frame.paint(role));
		wait(90);
	}
	println!();
}

fn bar(current: u16, max: u16) -> String {
	let filled = (current * BAR_WIDTH).div_ceil(max);
	let empty = BAR_WIDTH - filled;
	format!("[{}{}]", "█".repeat(filled.into()), "░".repeat(empty.into()))
}

pub fn health_change(label: &impl Display, before: Health, after: Health) {
	if *ENABLED {
		let (from, to) = (before.current(), after.current());
		for step in 0..=8 {
			let current = if from > to { from - (from - to) * step / 8 } else { from + (to - from) * step / 8 };
			print!("\r{label} {}", bar(current, after.max()).paint(after.role()));
			wait(45);
		}
		print!("\r");
	}
	println!("{label} {} {after}", bar(after.current(), after.max()).paint(after.role()));
}
