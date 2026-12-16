use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Position, Rect};
use ratatui::style::{Color, Style, Stylize};
use ratatui::text::{Line, Span, Text};
use ratatui::widgets::{Block, BorderType, Clear, List, ListState, Paragraph, Wrap};

use super::{Foe, Hud, Sprite, Strike, ansi};
use crate::health::Health;
use crate::style::Role;

const MIN_WIDTH: u16 = 60;
const MIN_HEIGHT: u16 = 20;
const DUEL_HEIGHT: u16 = 7;
const LOG_HEIGHT: u16 = 4;
const EMBERS: [&str; 4] = ["✦", "✧", "✶", "✷"];
const HERO: Sprite = [
	[r"    O      ", r"   /|\  /  ", r"    | \/   ", r"   / \     "],
	[r"    O      ", r"   /|\ |   ", r"    | \|   ", r"   / \     "],
];

#[derive(Debug, Default, Clone, Copy)]
pub struct Banner {
	pub art: &'static [&'static str],
	pub embers: &'static [&'static str],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
	Hero,
	Foe,
}

#[derive(Debug, Default)]
pub enum Prompt {
	#[default]
	Idle,
	Continue,
	Input {
		text: String,
		title: String,
	},
	Menu {
		decision: bool,
		entries: Vec<(Line<'static>, Line<'static>)>,
		selected: usize,
	},
}

#[derive(Debug, Default)]
pub struct View {
	pub banner: Banner,
	pub flames: Option<Banner>,
	pub flash: Option<Side>,
	pub foe: Option<Foe>,
	pub frame: usize,
	pub hud: Option<Hud>,
	pub log: Vec<Line<'static>>,
	pub projectile: Option<(Strike, u16)>,
	pub prompt: Prompt,
	pub scroll_back: usize,
	pub sheet: Option<(Vec<Line<'static>>, u16)>,
	pub typed: Option<usize>,
}

fn cells(count: usize) -> u16 {
	u16::try_from(count).unwrap_or(u16::MAX)
}

fn framed(title: &str, color: Color) -> Block<'_> {
	let block = Block::bordered().border_type(BorderType::Rounded).border_style(color);
	if title.is_empty() { block } else { block.title_top(format!(" {title} ").bold()) }
}

fn color(health: Health) -> Color {
	let role = health.role();
	if matches!(role, Role::Good) {
		Color::Green
	} else if matches!(role, Role::Warning) {
		Color::LightYellow
	} else {
		Color::Red
	}
}

fn bar(current: u16, max: u16, width: u16, color: Color) -> [Span<'static>; 2] {
	let filled = cells((usize::from(current) * usize::from(width)).div_ceil(usize::from(max.max(1)))).min(width);
	[
		Span::styled("█".repeat(filled.into()), Style::new().fg(color)),
		Span::styled("░".repeat((width - filled).into()), Style::new().dim()),
	]
}

fn centered(area: Rect, width: u16, height: u16) -> Rect {
	let (width, height) = (width.min(area.width), height.min(area.height));
	Rect::new(area.x + (area.width - width) / 2, area.y + (area.height - height) / 2, width, height)
}

fn art_width(art: &[&str]) -> u16 {
	cells(art.iter().map(|line| line.chars().count()).max().unwrap_or_default())
}

fn header(frame: &mut Frame<'_>, area: Rect, hud: &Hud, tick: usize) {
	let ember = Span::styled(format!(" {} ", EMBERS[tick / 2 % EMBERS.len()]), Style::new().light_red());
	let gold = Span::styled(format!("{}g ", hud.gold), Style::new().yellow().bold());
	let block = framed("PROJECT RED", Color::Red).title_top(Line::from(vec![ember, gold]).right_aligned());

	let mut spans = ansi::line(&hud.title).spans;
	spans.push(Span::raw(format!(" lv.{}  HP ", hud.level)));
	spans.extend(bar(hud.health.current(), hud.health.max(), 10, color(hud.health)));
	spans.push(Span::raw(format!(" {}/{}  Mana ", hud.health.current(), hud.health.max())));
	spans.extend(bar(hud.mana, hud.max_mana, 6, Color::Blue));
	spans.push(Span::raw(format!(" {}/{}", hud.mana, hud.max_mana)));
	frame.render_widget(Paragraph::new(Line::from(spans)).block(block), area);
}

fn sparks(frame: &mut Frame<'_>, area: Rect, tick: usize) {
	let inner = Rect::new(area.x + 1, area.y + 1, area.width.saturating_sub(2), area.height.saturating_sub(2));
	if inner.is_empty() {
		return;
	}
	for spark in 0..16_usize {
		let x = inner.x + cells((spark * 29 + 7) % usize::from(inner.width));
		let climbed = cells((tick / 2 + spark * 3) % usize::from(inner.height));
		let position = Position::new(x, inner.bottom() - 1 - climbed);
		if let Some(cell) = frame.buffer_mut().cell_mut(position)
			&& cell.symbol() == " "
		{
			cell.set_symbol(if spark % 2 == 0 { "·" } else { "*" });
			cell.set_fg(if spark % 3 == 0 { Color::Red } else { Color::Yellow });
		}
	}
}

fn banner(frame: &mut Frame<'_>, area: Rect, banner: Banner, tick: usize) {
	frame.render_widget(framed("", Color::Red), area);
	let height = cells(banner.art.len()) + 1;
	let place = centered(area, art_width(banner.art).max(art_width(banner.embers)), height);
	let mut lines: Vec<Line<'_>> = banner.art.iter().map(|&line| Line::from(line).red().bold()).collect();
	if !banner.embers.is_empty() {
		lines.push(Line::from(banner.embers[tick / 2 % banner.embers.len()]).light_yellow());
	}
	frame.render_widget(Paragraph::new(lines), place);
	sparks(frame, area, tick);
}

fn sprite(frame: &mut Frame<'_>, area: Rect, art: &Sprite, style: Style, tick: usize) {
	let lines: Vec<Line<'_>> = art[tick / 5 % art.len()].iter().map(|&line| Line::from(line)).collect();
	frame.render_widget(Paragraph::new(lines).style(style), area);
}

fn duel(frame: &mut Frame<'_>, area: Rect, view: &View, foe: Foe) {
	let block = framed("Fight", Color::Magenta);
	let inner = block.inner(area);
	frame.render_widget(block, area);

	let hit = |side: Side, style: Style| {
		if view.flash == Some(side) && view.frame.is_multiple_of(2) { Style::new().red().reversed() } else { style }
	};
	let foe_width = art_width(&foe.sprite[0]);
	let hero_area = Rect::new(inner.x + 2, inner.y, art_width(&HERO[0]), 4);
	let foe_area = Rect::new(inner.right().saturating_sub(foe_width + 2), inner.y, foe_width, 4);
	sprite(frame, hero_area, &HERO, hit(Side::Hero, Style::new().light_cyan()), view.frame);
	sprite(frame, foe_area, foe.sprite, hit(Side::Foe, Style::new().light_magenta()), view.frame);

	let gauges = Rect::new(inner.x + 1, inner.y + 4, inner.width.saturating_sub(2), 1);
	if let Some(hud) = &view.hud {
		let health = hud.health;
		let mut spans = bar(health.current(), health.max(), 16, color(health)).to_vec();
		spans.push(Span::raw(format!(" {}/{}", health.current(), health.max())));
		frame.render_widget(Line::from(spans), gauges);
	}
	let mut spans = vec![Span::styled(format!("{} ", foe.name), Style::new().magenta().bold())];
	spans.extend(bar(foe.health.current(), foe.health.max(), 12, color(foe.health)));
	spans.push(Span::raw(format!(" {}/{}", foe.health.current(), foe.health.max())));
	frame.render_widget(Line::from(spans).right_aligned(), gauges);

	if let Some((strike, percent)) = view.projectile {
		let (glyph, style, forward) = match strike {
			Strike::Hero => ("══▶", Style::new().light_cyan().bold(), true),
			Strike::Claw => ("◀══", Style::new().light_magenta().bold(), false),
			Strike::Heavy => ("◀◀◀◀◀", Style::new().light_red().bold(), false),
		};
		let (start, end) = (hero_area.right(), foe_area.x.saturating_sub(cells(glyph.chars().count())));
		let travelled = cells(usize::from(end.saturating_sub(start)) * usize::from(percent) / 100);
		let x = if forward { start + travelled } else { end.saturating_sub(travelled) };
		let width = cells(glyph.chars().count());
		frame.render_widget(Span::styled(glyph, style), Rect::new(x, inner.y + 1, width, 1).intersection(inner));
	}
}

fn truncated(line: &Line<'static>, mut count: usize) -> Line<'static> {
	let spans = line.spans.iter().map(|span| {
		let kept: String = span.content.chars().take(count).collect();
		count -= kept.chars().count();
		Span::styled(kept, span.style)
	});
	Line::from(spans.collect::<Vec<_>>())
}

fn story(frame: &mut Frame<'_>, area: Rect, view: &View) {
	let mut lines = view.log.clone();
	if let Some(typed) = view.typed
		&& let Some(last) = lines.last_mut()
	{
		*last = truncated(last, typed);
	}
	let block = framed(if view.scroll_back > 0 { "Story (older)" } else { "Story" }, Color::DarkGray);
	let inner = block.inner(area);
	let text = Paragraph::new(Text::from(lines)).wrap(Wrap { trim: false });
	let hidden = text.line_count(inner.width).saturating_sub(inner.height.into());
	let text = text.scroll((cells(hidden.saturating_sub(view.scroll_back)), 0)).block(block);
	frame.render_widget(text, area);
}

fn menu(
	frame: &mut Frame<'_>,
	area: Rect,
	view: &View,
	decision: bool,
	entries: &[(Line<'static>, Line<'static>)],
	selected: usize,
) {
	let has_details = entries.iter().any(|(_, detail)| detail.width() > 0);
	let widest = entries.iter().map(|(label, _)| label.width()).max().unwrap_or_default();
	let title = if decision { "Your choice" } else { "What do you do?" };
	let list_width = if has_details { cells(widest.max(title.len()) + 8).min(area.width - 24) } else { area.width };
	let [list_area, detail_area] = Layout::horizontal([Constraint::Length(list_width), Constraint::Min(0)]).areas(area);

	let block = if decision {
		let pulse = if (view.frame / 4).is_multiple_of(2) { Color::LightYellow } else { Color::Red };
		framed(title, pulse).border_type(BorderType::Double)
	} else {
		framed(title, Color::Cyan)
	};
	let labels: Vec<Line<'static>> = entries.iter().map(|(label, _)| label.clone()).collect();
	let arrow = if (view.frame / 4).is_multiple_of(2) { "▶ " } else { "▷ " };
	let list = List::new(labels).block(block).highlight_symbol(arrow).highlight_style(Style::new().reversed());
	frame.render_stateful_widget(list, list_area, &mut ListState::default().with_selected(Some(selected)));

	if has_details && let Some((_, detail)) = entries.get(selected) {
		let text = Paragraph::new(detail.clone()).wrap(Wrap { trim: true }).block(framed("Details", Color::DarkGray));
		frame.render_widget(text, detail_area);
	}
}

fn prompt(frame: &mut Frame<'_>, area: Rect, view: &View) {
	let cursor = if (view.frame / 5).is_multiple_of(2) { "█" } else { " " };
	match &view.prompt {
		Prompt::Idle => frame.render_widget(framed(EMBERS[view.frame % EMBERS.len()], Color::DarkGray), area),
		Prompt::Continue => {
			let text = Line::from(format!("Press any key to continue {cursor}")).centered();
			frame.render_widget(Paragraph::new(text).block(framed("", Color::Yellow)), area);
		}
		Prompt::Input { text, title } => {
			let line = Line::from(vec![Span::raw(format!("> {text}")), Span::raw(cursor)]);
			frame.render_widget(Paragraph::new(line).block(framed(title, Color::Cyan)), area);
		}
		Prompt::Menu { decision, entries, selected } => menu(frame, area, view, *decision, entries, *selected),
	}
}

fn help(view: &View) -> &'static str {
	if view.sheet.is_some() {
		return "Up/Down scroll, any other key closes";
	}
	match &view.prompt {
		Prompt::Idle => "Any key skips the text",
		Prompt::Continue => "Any key",
		Prompt::Input { .. } => "Type your answer, Enter confirms",
		Prompt::Menu { entries, .. } if entries.last().is_some_and(|(label, _)| label.to_string() == "Back") => {
			"Up/Down move, Enter choose, 1-9 shortcut, Esc back, PgUp/PgDn story"
		}
		Prompt::Menu { .. } => "Up/Down move, Enter choose, 1-9 shortcut, PgUp/PgDn story",
	}
}

fn overlay(frame: &mut Frame<'_>, view: &View) {
	let screen = frame.area();
	if let Some(flames) = view.flames {
		let area =
			centered(screen, art_width(flames.art).max(art_width(flames.embers)) + 8, cells(flames.art.len()) + 4);
		frame.render_widget(Clear, area);
		banner(frame, area, flames, view.frame);
	}
	if let Some((lines, scroll)) = &view.sheet {
		let area = centered(screen, 52, cells(lines.len()) + 2);
		frame.render_widget(Clear, area);
		let text = Paragraph::new(Text::from(lines.clone())).scroll((*scroll, 0));
		frame.render_widget(text.block(framed("Character", Color::Cyan)), area);
	}
}

pub fn draw(frame: &mut Frame<'_>, view: &View) {
	let area = frame.area();
	if area.width < MIN_WIDTH || area.height < MIN_HEIGHT {
		let message = format!("Enlarge the window to at least {MIN_WIDTH}x{MIN_HEIGHT}.");
		frame.render_widget(Paragraph::new(message).wrap(Wrap { trim: true }), area);
		return;
	}

	let top = if view.hud.is_some() { 3 } else { cells(view.banner.art.len()) + 3 };
	let fight = if view.foe.is_some() { DUEL_HEIGHT } else { 0 };
	let wanted = match &view.prompt {
		Prompt::Menu { entries, .. } => cells(entries.len()) + 2,
		Prompt::Idle | Prompt::Continue | Prompt::Input { .. } => 3,
	};
	let room = area.height.saturating_sub(top + fight + LOG_HEIGHT + 1);
	let [top_area, duel_area, story_area, prompt_area, help_area] = Layout::vertical([
		Constraint::Length(top),
		Constraint::Length(fight),
		Constraint::Min(0),
		Constraint::Length(wanted.min(room.max(3))),
		Constraint::Length(1),
	])
	.areas(area);

	match &view.hud {
		Some(hud) => header(frame, top_area, hud, view.frame),
		None => banner(frame, top_area, view.banner, view.frame),
	}
	if let Some(foe) = view.foe {
		duel(frame, duel_area, view, foe);
	}
	story(frame, story_area, view);
	prompt(frame, prompt_area, view);
	frame.render_widget(Line::from(format!(" {}", help(view))).dim(), help_area);
	overlay(frame, view);
}

#[cfg(test)]
#[allow(clippy::print_stdout, reason = "`cargo test -- --nocapture` shows the rendered screens")]
mod tests {
	use ratatui::Terminal;
	use ratatui::backend::TestBackend;

	use super::{Banner, Prompt, View, draw};
	use crate::health::Health;
	use crate::monster::Monster;
	use crate::style::{Paint, Role};
	use crate::ui::{Hud, Strike, ansi};

	fn render(name: &str, view: &View, width: u16, height: u16) -> String {
		let mut terminal = Terminal::new(TestBackend::new(width, height)).expect("test terminal");
		terminal.draw(|frame| draw(frame, view)).expect("draw");
		let rows: Vec<String> = terminal
			.backend()
			.buffer()
			.content
			.chunks(width.into())
			.map(|row| row.iter().map(ratatui::buffer::Cell::symbol).collect())
			.collect();
		let screen = rows.join("\n");
		println!("=== {name}\n{screen}");
		screen
	}

	fn menu(labels: &[&str], decision: bool) -> Prompt {
		let entries = labels
			.iter()
			.map(|label| {
				let (name, detail) = label.split_once(" - ").unwrap_or((label, ""));
				(ansi::line(name), ansi::line(detail))
			})
			.collect();
		Prompt::Menu { decision, entries, selected: 0 }
	}

	fn hud() -> Hud {
		Hud {
			gold: 65000,
			health: Health::new(120, 180),
			level: 12,
			mana: 15,
			max_mana: 30,
			title: format!("{} the {}", "Abcdefghijklmnop".paint(Role::Hero), "Human".paint(Role::Hero)),
		}
	}

	#[test]
	fn title_screen_shows_the_banner_and_the_menu() {
		let banner = Banner { art: &["P R O J E C T   R E D"], embers: &["~ the ember ~"] };
		let view = View { banner, prompt: menu(&["Continue", "New game", "Quit"], false), ..View::default() };
		let screen = render("title", &view, 80, 24);
		assert!(screen.contains("P R O J E C T") && screen.contains("New game"));
	}

	#[test]
	fn longest_merchant_menu_fits_with_the_longest_header() {
		let labels = [
			"Health Potion: 3g - restores 50 HP",
			"Mana Potion: 5g - restores 20 mana",
			"Poison Potion: 6g - hurts you, 10 damage a second for 3 seconds",
			"Spell Book: Fireball: 25g - teaches Fireball",
			"Wolf Fur: 4g - crafting material",
			"Troll Skin: 7g - crafting material",
			"Boar Leather: 3g - crafting material",
			"Raven Feather: 1g - crafting material",
			"Inventory Upgrade: 30g - +10 inventory slots",
			"Back",
		];
		let view = View { hud: Some(hud()), prompt: menu(&labels, false), ..View::default() };
		let screen = render("merchant", &view, 80, 24);
		assert!(screen.contains("Back") && screen.contains("restores 50 HP") && screen.contains("15/30"));
	}

	#[test]
	fn fight_shows_both_fighters_and_the_projectile() {
		let view = View {
			foe: Some(Monster::rowan().foe()),
			hud: Some(hud()),
			log: ansi::lines("--- Turn 1 ---\nYour turn."),
			projectile: Some((Strike::Hero, 50)),
			prompt: menu(&["Attack - 27 damage", "Inventory", "Spells"], false),
			..View::default()
		};
		let screen = render("fight", &view, 80, 24);
		assert!(screen.contains("Rowan the Betrayer") && screen.contains("100/100") && screen.contains("══▶"));
		assert!(screen.contains("Spells") && screen.contains("120/180") && screen.contains("What do you do?"));
	}

	#[test]
	fn choice_box_and_character_sheet() {
		let prompt = menu(&["Spare the wolf", "Finish it"], true);
		let log = ansi::lines("The wolf drags itself to a hollow log. Two pups stare out at you.");
		let view = View { hud: Some(hud()), log, prompt, ..View::default() };
		assert!(render("choice", &view, 80, 24).contains("Your choice"));

		let sheet = Some((ansi::lines("Name: Bob\nHealth: 40/80\nSkills: Punch"), 0));
		let view = View { hud: Some(hud()), sheet, ..View::default() };
		assert!(render("sheet", &view, 80, 24).contains("Skills: Punch"));
	}

	#[test]
	fn small_windows_get_a_message_instead_of_a_broken_layout() {
		assert!(render("small", &View::default(), 40, 10).contains("Enlarge the window"));
	}
}
