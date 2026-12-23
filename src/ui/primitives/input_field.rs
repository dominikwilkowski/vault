use floem::{
	peniko::{Brush, Color},
	reactive::RwSignal,
	text::Alignment,
	views::{Decorators, PlaceholderTextClass, TextInput},
};

use crate::ui::colors::*;

pub fn input_field(value: RwSignal<String>) -> TextInput {
	TextInput::new(value).style(move |s| {
		s.padding_left(5)
			.padding_bottom(5)
			.padding_top(4)
			.border_radius(2)
			.border_color(C_TOP_TEXT)
			.background(C_MAIN_BG)
			.cursor_color(Brush::Solid(C_FOCUS.multiply_alpha(0.5)))
			.hover(|s| s.background(C_FOCUS.multiply_alpha(0.05)))
			.focus(|s| {
				s.border_color(C_FOCUS)
					.outline_color(C_FOCUS)
					// the placeholder only shows while the input is not focused, floem picks
					// its colour up again when the alignment of the text changes
					.text_align(Alignment::Start)
					.class(PlaceholderTextClass, |s| s.color(Color::TRANSPARENT))
			})
			.focus_visible(|s| s.outline(1))
			// the placeholder is drawn in the default font, whatever font the input has
			.class(PlaceholderTextClass, |s| {
				s.color(C_MAIN_TEXT.multiply_alpha(0.5))
					.font_family(String::from("sans-serif"))
			})
	})
}
