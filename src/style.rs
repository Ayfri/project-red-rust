use std::fmt::{self, Display};

#[derive(Debug, Clone, Copy)]
pub enum Role {
	Bad,
	Gold,
	Good,
	Hero,
	Item,
	Mana,
	Monster,
	Muted,
	Npc,
	Number,
	Spell,
	Title,
	Warning,
}

impl Role {
	pub const fn code(self) -> &'static str {
		match self {
			Self::Bad => "31",
			Self::Gold => "33",
			Self::Good => "32",
			Self::Hero => "1;36",
			Self::Item => "94",
			Self::Mana => "34",
			Self::Monster => "1;35",
			Self::Muted => "2",
			Self::Npc => "1;92",
			Self::Number => "1",
			Self::Spell => "95",
			Self::Title => "1;4",
			Self::Warning => "93",
		}
	}
}

#[derive(Debug, Clone, Copy)]
pub struct Painted<T> {
	role: Role,
	value: T,
}

impl<T: Display> Display for Painted<T> {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		write!(f, "\x1b[{}m", self.role.code())?;
		self.value.fmt(f)?;
		f.write_str("\x1b[0m")
	}
}

pub trait Paint: Display + Sized {
	fn paint(self, role: Role) -> Painted<Self> {
		Painted { role, value: self }
	}
}

impl<T: Display> Paint for T {}

pub fn coins(amount: u16) -> Painted<String> {
	format!("{amount}g").paint(Role::Gold)
}
