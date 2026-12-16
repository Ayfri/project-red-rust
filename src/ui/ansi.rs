use ratatui::style::Style;
use ratatui::text::{Line, Span};

pub fn style(codes: &str) -> Style {
	codes.split(';').fold(Style::new(), |style, code| match code {
		"1" => style.bold(),
		"2" => style.dim(),
		"4" => style.underlined(),
		"31" => style.red(),
		"32" => style.green(),
		"33" => style.yellow(),
		"34" => style.blue(),
		"35" => style.magenta(),
		"36" => style.cyan(),
		"92" => style.light_green(),
		"93" => style.light_yellow(),
		"94" => style.light_blue(),
		"95" => style.light_magenta(),
		_ => style,
	})
}

pub fn line(text: &str) -> Line<'static> {
	let mut parts = text.split('\x1b');
	let mut spans: Vec<Span<'static>> = parts.next().map(|plain| Span::raw(plain.to_owned())).into_iter().collect();
	for part in parts {
		if let Some((codes, rest)) = part.strip_prefix('[').and_then(|part| part.split_once('m')) {
			spans.push(Span::styled(rest.to_owned(), style(codes)));
		}
	}
	spans.retain(|span| !span.content.is_empty());
	Line::from(spans)
}

pub fn lines(text: &str) -> Vec<Line<'static>> {
	text.split('\n').map(line).collect()
}

#[cfg(test)]
mod tests {
	use ratatui::style::{Color, Modifier};

	use super::line;
	use crate::style::{Paint, Role};

	#[test]
	fn painted_text_becomes_styled_spans() {
		let parsed = line(&format!("Hi {}!", "Bob".paint(Role::Hero)));
		assert_eq!(parsed.to_string(), "Hi Bob!");
		assert_eq!(parsed.spans[1].style.fg, Some(Color::Cyan));
		assert!(parsed.spans[1].style.add_modifier.contains(Modifier::BOLD));
		assert_eq!(parsed.spans[2].style.fg, None);
	}
}
