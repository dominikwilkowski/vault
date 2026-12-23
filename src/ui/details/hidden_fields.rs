use floem::{
	peniko::Brush,
	reactive::{Context, RwSignal, SignalGet, SignalUpdate},
	style::Display,
	views::{dyn_stack, svg, Container, Decorators, SvgColor},
	IntoView,
};

use crate::{
	db::DbFields,
	ui::{
		colors::*,
		details::list_item::{list_item, ListItem},
		primitives::{
			button::{icon_button, ButtonVariant, IconButton},
			tooltip::TooltipSignals,
		},
	},
};

pub struct HiddeFields {
	pub id: usize,
	pub hidden_field_list: RwSignal<imbl::Vector<DbFields>>,
	pub field_list: RwSignal<imbl::Vector<DbFields>>,
	pub hidden_field_len: RwSignal<usize>,
	pub main_scroll_to: RwSignal<f32>,
}

pub fn hidden_fields(param: HiddeFields) -> impl IntoView {
	let HiddeFields {
		id,
		hidden_field_list,
		field_list,
		hidden_field_len,
		main_scroll_to,
	} = param;

	let tooltip_signals = Context::get::<TooltipSignals>()
		.expect("No tooltip_signals context provider");

	let is_expanded = RwSignal::new(false);

	let expand_icon = include_str!("../icons/expand.svg");
	let contract_icon = include_str!("../icons/contract.svg");
	let line = include_str!("../icons/line.svg");

	(
		(
			Container::new(svg(move || String::from(line)).style(|s| {
				s.height(1)
					.width(120)
					.set(SvgColor, Some(Brush::Solid(C_MAIN_BG_BORDER)))
			}))
			.style(|s| s.justify_center().margin_bottom(10)),
			dyn_stack(
				move || hidden_field_list.get(),
				move |item| *item,
				move |field| {
					list_item(ListItem {
						id,
						field,
						hidden_field_list,
						field_list,
						hidden_field_len,
						is_hidden: true,
						sorted_field_list: None,
						dragger_id: None,
						field_id: None,
					})
					.style(|s| s.padding_bottom(5))
				},
			)
			.style(|s| s.display(Display::Flex).flex_col()),
		)
			.style(move |s| {
				s.flex_col()
					.display(Display::None)
					.margin_bottom(15)
					.margin_top(10)
					.apply_if(is_expanded.get(), |s| s.display(Display::Flex))
			}),
		(
			svg(move || String::from(line)).style(|s| {
				s.height(1)
					.width(120)
					.margin_left(8)
					.set(SvgColor, Some(Brush::Solid(C_MAIN_BG_BORDER)))
			}),
			Container::new(icon_button(
				IconButton {
					variant: ButtonVariant::Tiny,
					icon: String::from(expand_icon),
					icon2: Some(String::from(contract_icon)),
					bubble: Some(hidden_field_len),
					tooltip: format!(
						"Show {} hidden field{}",
						hidden_field_len.get(),
						if hidden_field_len.get() > 1 { "s" } else { "" }
					),
					tooltip2: Some(String::from("Hide hidden field")),
					switch: Some(is_expanded),
					tooltip_signals,
				},
				move || {
					if is_expanded.get() {
						is_expanded.set(true);
						main_scroll_to.set(100.0);
					} else {
						is_expanded.set(false);
					}
				},
			))
			.style(|s| s.width(28)),
			svg(move || String::from(line)).style(|s| {
				s.height(1)
					.width(120)
					.set(SvgColor, Some(Brush::Solid(C_MAIN_BG_BORDER)))
			}),
		)
			.style(|s| s.flex().items_center().justify_center().col_gap(4)),
	)
		.style(move |s| {
			s.flex_col()
				.apply_if(hidden_field_len.get() < 1, |s| s.display(Display::None))
		})
}
