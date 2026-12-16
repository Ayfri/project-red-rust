use std::env;
use std::fs;
use std::io;
use std::path::PathBuf;

use crate::adventure::Adventure;
use crate::character::Character;
use crate::style::{Paint, Role};
use crate::ui::log;

const MAGIC: &[u8] = b"RED\x01";

pub struct Writer {
	bytes: Vec<u8>,
}

impl Writer {
	pub fn byte(&mut self, value: u8) {
		self.bytes.push(value);
	}

	pub fn number(&mut self, value: u16) {
		self.bytes.extend(value.to_le_bytes());
	}

	pub fn text(&mut self, value: &str) {
		self.byte(u8::try_from(value.len()).expect("saved texts are short"));
		self.bytes.extend(value.as_bytes());
	}

	pub fn one_of<T: PartialEq>(&mut self, all: &[T], value: &T) {
		let index = all.iter().position(|other| other == value).expect("every saved value is listed");
		self.byte(u8::try_from(index).expect("saved lists are short"));
	}
}

pub struct Reader<'a> {
	bytes: &'a [u8],
}

impl<'a> Reader<'a> {
	fn take(&mut self, count: usize) -> Option<&'a [u8]> {
		let (taken, rest) = self.bytes.split_at_checked(count)?;
		self.bytes = rest;
		Some(taken)
	}

	pub fn byte(&mut self) -> Option<u8> {
		self.take(1).map(|taken| taken[0])
	}

	pub fn number(&mut self) -> Option<u16> {
		self.take(2)?.try_into().ok().map(u16::from_le_bytes)
	}

	pub fn text(&mut self) -> Option<String> {
		let length = self.byte()?;
		String::from_utf8(self.take(length.into())?.to_vec()).ok()
	}

	pub fn one_of<T: Copy>(&mut self, all: &[T]) -> Option<T> {
		all.get(usize::from(self.byte()?)).copied()
	}
}

fn checksum(bytes: &[u8]) -> u32 {
	bytes.iter().fold(0x811c_9dc5, |hash, &byte| (hash ^ u32::from(byte)).wrapping_mul(0x0100_0193))
}

fn encode(character: &Character, adventure: &Adventure) -> Vec<u8> {
	let mut writer = Writer { bytes: MAGIC.to_vec() };
	character.encode(&mut writer);
	adventure.encode(&mut writer);
	let sum = checksum(&writer.bytes);
	writer.bytes.extend(sum.to_le_bytes());
	writer.bytes
}

fn decode(bytes: &[u8]) -> Option<(Character, Adventure)> {
	let (body, sum) = bytes.split_last_chunk()?;
	if checksum(body) != u32::from_le_bytes(*sum) {
		return None;
	}
	let mut reader = Reader { bytes: body.strip_prefix(MAGIC)? };
	Some((Character::decode(&mut reader)?, Adventure::decode(&mut reader)?))
}

fn path() -> PathBuf {
	env::var_os("PROJECT_RED_SAVE").map_or_else(|| PathBuf::from("project-red.sav"), PathBuf::from)
}

pub fn exists() -> bool {
	path().exists()
}

pub fn load() -> Option<(Character, Adventure)> {
	decode(&fs::read(path()).ok()?)
}

fn replace(bytes: &[u8]) -> io::Result<()> {
	let temporary = path().with_extension("tmp");
	fs::write(&temporary, bytes)?;
	fs::rename(temporary, path())
}

pub fn write(character: &Character, adventure: &Adventure) {
	if let Err(error) = replace(&encode(character, adventure)) {
		log!("{} {error}", "Could not save your game:".paint(Role::Bad));
	}
}

#[cfg(test)]
mod tests {
	use super::{decode, encode};
	use crate::adventure::Adventure;
	use crate::character::{Character, Class};
	use crate::item::{ADVENTURER_HAT, FIREBALL_BOOK, HEALTH_POTION, WOLF_FUR};

	fn sample() -> Vec<u8> {
		let mut character = Character::new("Bob".to_owned(), Class::Elf);
		for item in [HEALTH_POTION, WOLF_FUR, HEALTH_POTION, FIREBALL_BOOK, ADVENTURER_HAT] {
			character.add_item(item);
		}
		character.use_item(FIREBALL_BOOK);
		character.use_item(ADVENTURER_HAT);
		character.gain_experience(250);
		encode(&character, &Adventure::default())
	}

	#[test]
	fn loading_restores_what_was_saved() {
		let bytes = sample();
		let (character, adventure) = decode(&bytes).expect("a fresh save loads");
		assert_eq!(encode(&character, &adventure), bytes);
	}

	#[test]
	fn damaged_files_are_rejected() {
		let bytes = sample();
		for length in 0..bytes.len() {
			assert!(decode(&bytes[..length]).is_none(), "truncated at {length}");
		}
		for position in 0..bytes.len() {
			let mut damaged = bytes.clone();
			damaged[position] ^= 0x40;
			assert!(decode(&damaged).is_none(), "flipped byte {position}");
		}
	}
}
