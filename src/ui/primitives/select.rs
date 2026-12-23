use floem::{
	event::{listener, EventPropagation},
	reactive::{Effect, RwSignal, SignalGet, SignalUpdate},
	style::{CursorStyle, Display, Position},
	ui_events::keyboard::Code,
	views::{
		scroll::VerticalInset, svg, Decorators, Label, Overlay, Scroll, Stack,
	},
	IntoView,
};

use crate::ui::{
	colors::*, focus::has_focus, primitives::styles::SCROLLBAR_WIDTH,
};

pub fn select<
	T: std::fmt::Display + Clone + 'static + std::default::Default,
>(
	value: RwSignal<usize>,
	options: Vec<(usize, T)>,
	on_change: impl Fn(usize) + 'static,
) -> impl IntoView {
	let chevron_icon = include_str!("../icons/chevron.svg");

	let selected_text = options
		.clone()
		.into_iter()
		.find(|(id, _)| *id == value.get())
		.unwrap_or((0, Default::default()))
		.1;
	let select_text = RwSignal::new(selected_text);
	let is_open = RwSignal::new(false);

	let options_backup = options.clone();
	Effect::new(move |_| {
		let new_value = options_backup
			.clone()
			.into_iter()
			.find(|(option_id, _)| *option_id == value.get())
			.unwrap_or((0, Default::default()))
			.1;
		select_text.set(new_value);
		is_open.set(false);
		on_change(value.get());
	});

	let height = 25;

	(
		(
			Label::derived(move || select_text.get())
				.style(|s| s.width(80).text_ellipsis().selectable(false)),
			svg(move || String::from(chevron_icon))
				.style(move |s| s.height(height - 5).width(height - 5)),
		)
			.style(|s| s.keyboard_navigable())
			.on_event_cont(listener::Click, move |_, _| {
				is_open.set(!is_open.get());
			})
			.on_event(listener::KeyDown, move |cx, event| {
				if has_focus(cx) && event.code == Code::Escape {
					is_open.set(false);
					EventPropagation::Stop
				} else {
					EventPropagation::Continue
				}
			})
			.style(move |s| {
				s.position(Position::Relative)
					.items_center()
					.flex_grow(1.0_f32)
					.height(height)
					.padding(3)
					.padding_left(8)
					.border_radius(3)
					.border(1)
					.border_color(C_TOP_TEXT)
					.border_radius(2)
					.box_shadow_blur(0.3)
					.box_shadow_color(C_SHADOW_3)
					.box_shadow_spread(0)
					.box_shadow_h_offset(2)
					.box_shadow_v_offset(2)
					.background(C_MAIN_BG)
					.hover(|s| {
						s.background(C_SIDE_BG_SELECTED.multiply_alpha(0.6))
							.cursor(CursorStyle::Pointer)
					})
					.active(|s| {
						s.background(C_SIDE_BG_SELECTED)
							.margin_top(1)
							.padding_bottom(2)
							.box_shadow_h_offset(0)
							.box_shadow_v_offset(0)
					})
					.focus_visible(|s| s.outline(1).outline_color(C_FOCUS))
			}),
		// z-index only orders siblings now; an overlay paints above the rows below
		Overlay::new(
			Scroll::new(
				(Stack::vertical_from_iter(options.into_iter().map(|(id, option)| {
					option
						.clone()
						.to_string()
						.style(|s| s.keyboard_navigable())
						.on_event_stop(listener::Click, move |_, _| {
							value.set(id);
						})
						.on_event(listener::KeyDown, move |cx, event| {
							if has_focus(cx) && event.code == Code::Escape {
								is_open.set(false);
								EventPropagation::Stop
							} else {
								EventPropagation::Continue
							}
						})
						.style(move |s| {
							s.padding(4)
								.padding_right(10)
								.margin(1)
								.width_full()
								.flex_grow(1.0_f32)
								.hover(|s| {
									s.background(C_FOCUS.multiply_alpha(0.2))
										.cursor(CursorStyle::Pointer)
								})
								.focus_visible(|s| s.outline(1).outline_color(C_FOCUS))
								.apply_if(id == value.get(), |s| {
									s.background(C_SIDE_BG_SELECTED)
								})
						})
				}))
				.style(|s| s.flex_grow(1.0_f32).width_full()),)
					.style(|s| {
						s.flex_col()
							.flex_grow(1.0_f32)
							.width_full()
							.margin_right(-SCROLLBAR_WIDTH)
							.margin_bottom(-SCROLLBAR_WIDTH)
					}),
			)
			.style(move |s| {
				s.position(Position::Absolute)
					.inset_top(0)
					.margin_top(5)
					.flex_grow(1.0_f32)
					.min_width_full()
					.max_height(100)
					.background(C_SIDE_BG.multiply_alpha(0.6))
					.box_shadow_blur(4)
					.box_shadow_color(C_SHADOW_2)
					.box_shadow_spread(2)
					.box_shadow_h_offset(2)
					.box_shadow_v_offset(2)
					.border_radius(3)
					.border(1)
					.border_color(C_TOP_TEXT)
					// the scroll bar stays inside the border
					.set(VerticalInset, 1.0)
					.z_index(200)
					.display(Display::None)
					.apply_if(is_open.get(), |s| s.display(Display::Flex))
			}),
		)
		.style(|s| s.width_full().height(0)),
	)
		.style(|s| s.flex_col().position(Position::Relative))
}
