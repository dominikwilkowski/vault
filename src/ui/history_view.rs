use crate::ui::secret;

use chrono::{DateTime, Local, Utc};
use std::sync::Arc;

use floem::{
	event::listener,
	reactive::{Context, RwSignal, SignalGet, SignalUpdate, SignalWith},
	ui_events::keyboard::{Key, NamedKey},
	views::{virtual_stack, Container, Decorators, Label, Scroll},
	HasViewId, IntoView,
};

use crate::{
	db::{Db, DbFields, DynFieldKind},
	ui::{
		colors::*,
		details::{
			button_slots::{clipboard_button_slot, view_button_slot, ViewButtonSlot},
			detail_view::{
				MULTILINE_HEIGHT, SECRET_MULTILINE_PLACEHOLDER, SECRET_PLACEHOLDER,
			},
			list_item::replace_consecutive_newlines,
		},
		primitives::{
			styles::{self, SCROLLBAR_WIDTH},
			tooltip::{tooltip_view, TooltipSignals},
		},
	},
};

const HISTORY_LINE_HEIGHT: f64 = 31.0;
const PADDING: f64 = 10.0;

fn history_line(
	idx: usize,
	id: usize,
	field: DbFields,
	date: u64,
	tooltip_signals: TooltipSignals,
	db: Arc<Db>,
) -> impl IntoView {
	let view_button_switch = RwSignal::new(false);

	let dyn_field_kind = db.get_field_kind(&id, &field);
	let is_secret = match dyn_field_kind {
		DynFieldKind::TextLine
		| DynFieldKind::MultiLine
		| DynFieldKind::Url
		| DynFieldKind::Heading => false,
		DynFieldKind::TextLineSecret | DynFieldKind::MultiLineSecret => true,
	};

	let is_multiline = matches!(
		dyn_field_kind,
		DynFieldKind::MultiLine | DynFieldKind::MultiLineSecret
	);

	let field_value = if is_secret {
		RwSignal::new(if is_multiline {
			String::from(SECRET_MULTILINE_PLACEHOLDER)
		} else {
			String::from(SECRET_PLACEHOLDER)
		})
	} else {
		RwSignal::new(db.get_n_by_field(&id, &field, idx))
	};

	let db_view_button = db.clone();

	let datetime_utc: DateTime<Utc> =
		DateTime::from_timestamp(date as i64, 0).unwrap();
	let datetime_local: DateTime<Local> = datetime_utc.with_timezone(&Local);

	(
		datetime_local
			.format("%v")
			.to_string()
			.style(|s| s.color(C_SIDE_TEXT_INACTIVE).font_size(9.0).min_width(60))
			.on_event_cont(listener::PointerEnter, move |_, _| {
				tooltip_signals.show(datetime_local.to_rfc2822());
			})
			.on_event_cont(listener::PointerLeave, move |_, _| {
				tooltip_signals.hide();
			}),
		Container::new(
			Scroll::new(
				Label::derived(move || {
					field_value.with(|value| replace_consecutive_newlines(value))
				})
				.style(styles::monospace)
				.style(|s| s.margin_bottom(-SCROLLBAR_WIDTH))
				.style(move |s| {
					s.apply_if(is_multiline, |s| {
						s.padding_top(PADDING).padding_bottom(PADDING)
					})
				}),
			)
			.style(move |s| {
				s.flex_grow(1.0_f32)
					.width(80)
					.apply_if(is_multiline, |s| s.height(MULTILINE_HEIGHT + PADDING))
			}),
		)
		.into_any()
		.style(|s| s.flex_grow(1.0_f32).width(80)),
		view_button_slot(
			ViewButtonSlot {
				switch: view_button_switch,
				is_shown: is_secret,
				is_multiline,
				field_value,
			},
			move || db_view_button.get_n_by_field(&id, &field, idx),
		),
		clipboard_button_slot(move || db.get_n_by_field(&id, &field, idx)),
	)
		.on_cleanup(secret::wipe_later(field_value))
		.style(move |s| {
			s.flex()
				.flex_row()
				.width_full()
				.max_width_full()
				.height(HISTORY_LINE_HEIGHT)
				.apply_if(is_multiline, |s| s.height(MULTILINE_HEIGHT + PADDING))
				.col_gap(4)
				.padding_horiz(PADDING)
				.items_center()
				.background(if let 0 = idx % 2 {
					C_SIDE_BG
				} else {
					C_SIDE_BG_SELECTED.multiply_alpha(0.2)
				})
		})
}

pub fn history_view(
	id: usize,
	field: DbFields,
	dates: Vec<(usize, u64)>,
	tooltip_signals: TooltipSignals,
	db: Arc<Db>,
) -> impl IntoView {
	Context::provide(tooltip_signals);

	let dates_list: imbl::Vector<(usize, u64)> = dates.into();
	let dates_list = RwSignal::new(dates_list);

	let db_height = db.clone();

	let history_view = (
		Scroll::new(
			virtual_stack(
				move || dates_list.get(),
				move |item| *item,
				move |(idx, date)| {
					history_line(idx, id, field, date, tooltip_signals, db.clone())
				},
			)
			.item_size_fn(move |_| {
				if matches!(
					db_height.get_field_kind(&id, &field),
					DynFieldKind::MultiLine | DynFieldKind::MultiLineSecret
				) {
					MULTILINE_HEIGHT + PADDING
				} else {
					HISTORY_LINE_HEIGHT
				}
			})
			.style(|s| {
				s.flex_col().flex_grow(1.0_f32).margin_right(-SCROLLBAR_WIDTH)
			}),
		)
		.style(|s| s.width_full().height_full()),
		tooltip_view(tooltip_signals),
	)
		.style(|s| s.width_full().height_full())
		.on_event_cont(listener::PointerMove, move |_, event| {
			let pos = event.current.logical_point();
			tooltip_signals.mouse_pos.set((pos.x, pos.y));
		})
		.on_event_cont(listener::WindowResized, move |_, size| {
			tooltip_signals.window_size.set((size.width, size.height));
		});

	match std::env::var("DEBUG") {
		Ok(_) => {
			// for debugging the layout
			let id = history_view.view_id();
			history_view.on_event_stop(listener::KeyUp, move |_, e| {
				if e.key == Key::Named(NamedKey::F11) {
					id.inspect();
				}
			})
		},
		Err(_) => history_view,
	}
}
