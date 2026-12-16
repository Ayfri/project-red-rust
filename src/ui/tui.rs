use std::collections::HashMap;
use std::thread;
use std::time::{Duration, Instant};

use ratatui::DefaultTerminal;
use ratatui::crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};

use super::draw::{Banner, Prompt, Side, View, draw};
use super::{Foe, Strike, ansi};
use crate::health::Health;

const TICK: Duration = Duration::from_millis(100);
const FRAME: Duration = Duration::from_millis(30);
const QUIET: Duration = Duration::from_millis(20);
const LOG_LIMIT: usize = 300;

pub struct Tui {
	cursors: HashMap<String, usize>,
	skipping: bool,
	started: Instant,
	terminal: DefaultTerminal,
	pub view: View,
}

impl Tui {
	pub fn new() -> Option<Self> {
		let Ok(terminal) = ratatui::try_init() else {
			ratatui::restore();
			return None;
		};
		Some(Self {
			cursors: HashMap::new(),
			skipping: false,
			started: Instant::now(),
			terminal,
			view: View::default(),
		})
	}

	fn draw(&mut self) {
		self.view.frame = usize::try_from(self.started.elapsed().as_millis() / TICK.as_millis()).unwrap_or_default();
		self.terminal.draw(|frame| draw(frame, &self.view)).expect("cannot draw on the terminal");
	}

	fn key(timeout: Duration) -> Option<KeyCode> {
		if !event::poll(timeout).expect("cannot read from the terminal") {
			return None;
		}
		let Event::Key(key) = event::read().expect("cannot read from the terminal") else {
			return None;
		};
		if key.kind != KeyEventKind::Press {
			return None;
		}
		if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
			ratatui::restore();
			std::process::exit(0);
		}
		Some(key.code)
	}

	fn forget_pending_keys() {
		while event::poll(QUIET).expect("cannot read from the terminal") {
			Self::key(Duration::ZERO);
		}
	}

	fn next_key(&mut self) -> KeyCode {
		loop {
			self.draw();
			if let Some(code) = Self::key(TICK) {
				return code;
			}
		}
	}

	fn animate(&mut self, steps: u16, delay: Duration, mut update: impl FnMut(&mut View, u16)) {
		for step in 0..=steps {
			update(&mut self.view, step);
			self.draw();
			thread::sleep(delay);
		}
	}

	pub fn pause(&mut self, duration: Duration) {
		let start = Instant::now();
		while start.elapsed() < duration {
			self.draw();
			thread::sleep(FRAME);
		}
	}

	pub fn log(&mut self, text: &str) {
		self.view.log.extend(ansi::lines(text));
		let excess = self.view.log.len().saturating_sub(LOG_LIMIT);
		self.view.log.drain(..excess);
		self.view.scroll_back = 0;
		self.draw();
	}

	pub fn narrate(&mut self, text: &str) {
		self.log(text);
		let length = self.view.log.last().map_or(0, |line| line.to_string().chars().count());
		for shown in (0..length).step_by(2) {
			if self.skipping {
				break;
			}
			self.view.typed = Some(shown);
			self.draw();
			self.skipping = Self::key(Duration::from_millis(18)).is_some();
		}
		self.view.typed = None;
		self.draw();
	}

	#[expect(clippy::wildcard_enum_match_arm, reason = "only a few keys matter")]
	pub fn choose(&mut self, labels: &[String], decision: bool) -> usize {
		self.skipping = false;
		let entries: Vec<_> = labels
			.iter()
			.map(|label| {
				let (name, detail) = label.split_once(" - ").unwrap_or((label, ""));
				(ansi::line(name), ansi::line(detail))
			})
			.collect();
		let count = labels.len();
		let can_go_back = labels.last().is_some_and(|label| label == "Back");
		let mut selected = self.cursors.get(&labels[0]).copied().unwrap_or_default().min(count - 1);
		if decision {
			Self::forget_pending_keys();
		}
		let chosen = loop {
			self.view.prompt = Prompt::Menu { decision, entries: entries.clone(), selected };
			match self.next_key() {
				KeyCode::Up | KeyCode::Char('k') => selected = (selected + count - 1) % count,
				KeyCode::Down | KeyCode::Char('j') => selected = (selected + 1) % count,
				KeyCode::Enter => break selected,
				KeyCode::Esc if can_go_back => break count - 1,
				KeyCode::PageUp => self.view.scroll_back = (self.view.scroll_back + 4).min(self.view.log.len()),
				KeyCode::PageDown => self.view.scroll_back = self.view.scroll_back.saturating_sub(4),
				KeyCode::Char(digit) => {
					let index = digit.to_digit(10).map(|digit| (digit as usize + 9) % 10);
					if let Some(index) = index.filter(|&index| index < count) {
						break index;
					}
				}
				_ => {}
			}
		};
		self.cursors.insert(labels[0].clone(), chosen);
		self.view.prompt = Prompt::Idle;
		self.view.scroll_back = 0;
		chosen
	}

	#[expect(clippy::wildcard_enum_match_arm, reason = "only a few keys matter")]
	pub fn read_line(&mut self, title: &str, limit: usize) -> String {
		self.skipping = false;
		let mut text = String::new();
		Self::forget_pending_keys();
		loop {
			self.view.prompt = Prompt::Input { text: text.clone(), title: title.to_owned() };
			match self.next_key() {
				KeyCode::Enter => break,
				KeyCode::Backspace => {
					text.pop();
				}
				KeyCode::Char(character) if text.chars().count() < limit => text.push(character),
				_ => {}
			}
		}
		self.view.prompt = Prompt::Idle;
		text.trim().to_owned()
	}

	pub fn wait(&mut self) {
		self.view.prompt = Prompt::Continue;
		Self::forget_pending_keys();
		self.next_key();
		self.view.prompt = Prompt::Idle;
		self.skipping = false;
	}

	#[expect(clippy::wildcard_enum_match_arm, reason = "only a few keys matter")]
	pub fn sheet(&mut self, text: &str) {
		let lines = ansi::lines(text.trim());
		let last = u16::try_from(lines.len().saturating_sub(1)).unwrap_or(u16::MAX);
		let mut scroll = 0;
		loop {
			self.view.sheet = Some((lines.clone(), scroll));
			match self.next_key() {
				KeyCode::Up => scroll = scroll.saturating_sub(1),
				KeyCode::Down => scroll = (scroll + 1).min(last),
				_ => break,
			}
		}
		self.view.sheet = None;
	}

	pub fn burn(&mut self, flames: Banner) {
		self.view.flames = Some(flames);
		self.wait();
		self.view.flames = None;
	}

	pub fn clear(&mut self) {
		self.view.log.clear();
		self.view.scroll_back = 0;
	}

	fn flash(&mut self, side: Side) {
		self.animate(5, Duration::from_millis(60), |view, _| view.flash = Some(side));
		self.view.flash = None;
	}

	pub fn duel_start(&mut self, foe: Foe) {
		self.view.foe = Some(foe);
		self.flash(Side::Foe);
	}

	pub fn duel_end(&mut self) {
		self.pause(Duration::from_millis(700));
		self.view.foe = None;
	}

	pub fn strike(&mut self, strike: Strike) {
		self.animate(12, Duration::from_millis(22), |view, step| view.projectile = Some((strike, step * 100 / 12)));
		self.view.projectile = None;
		self.flash(match strike {
			Strike::Hero => Side::Foe,
			Strike::Claw | Strike::Heavy => Side::Hero,
		});
	}

	pub fn health(&mut self, side: Side, before: Health, after: Health) {
		let (from, to) = (before.current(), after.current());
		self.animate(8, FRAME, |view, step| {
			let current = if from > to { from - (from - to) * step / 8 } else { from + (to - from) * step / 8 };
			let health = Health::new(current, after.max());
			match side {
				Side::Hero => {
					if let Some(hud) = &mut view.hud {
						hud.health = health;
					}
				}
				Side::Foe => {
					if let Some(foe) = &mut view.foe {
						foe.health = health;
					}
				}
			}
		});
	}
}
