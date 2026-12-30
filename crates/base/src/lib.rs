//! Unstyled components: behavior, focus, overlays and accessibility. The look
//! is the app's.
//!
//! # Styling
//!
//! A component writes what it is and what it is doing as attributes, never as
//! classes, and an app's CSS selects them:
//!
//! - `part` names a component's own elements (`[part='thumb']`);
//! - `data-state` is its state (`on`/`off`, `checked`/`unchecked`/
//!   `indeterminate`, `open`/`closed`, `active`/`inactive`);
//! - `data-side` is the side of its anchor a surface opened on (`above`,
//!   `below`, `left`, `right`);
//! - `--value` is how far along a value is, from 0 to 1, for CSS to place;
//! - `disabled`, `aria-*` and `role` mean what they do in HTML.
//!
//! The only CSS shipped takes the engine's default look off buttons, fields,
//! links and tables, and positions surfaces. It sits in the cascade layer
//! `brayer-base`, so any rule outside a layer wins over it.
//!
//! Scrolling needs no component: the engine draws scrollbars wherever
//! `overflow` scrolls, and `scrollbar-width` and `scrollbar-color` style them.
//!
//! # State
//!
//! A component keeps its own state, starting from its `default_*` prop. Given
//! the prop itself (`checked`, `open`, `value`) it is controlled: it shows what
//! it was given, and a user's action only reports the change. The app then
//! patches it with the new value.
//!
//! Changes arrive through `Document::on_action` on the component or any
//! ancestor, each component's as its own type, such as [`SwitchChange`].
//!
//! # Editor
//!
//! `Editor` edits source code. It is behind the cargo feature `editor`: it
//! wraps the framework's code view, which depends on the kit, and nothing else
//! here does.
//!
//! # Groups
//!
//! [`Radio`]s, [`Toggle`]s, [`Tab`]s and an [`Accordion`]'s [`Collapsible`]s
//! are mounted anywhere under their group, with whatever layout between. The
//! group keeps the choice and moves focus with the arrow keys.

mod avatar;
mod button;
mod calendar;
mod checkbox;
mod collapsible;
mod color;
mod combobox;
mod dialog;
#[cfg(feature = "editor")]
mod editor;
mod grid;
mod group;
mod hover;
mod input;
mod link;
mod nav;
mod overlay;
mod pagination;
mod popover;
mod popup;
mod progress;
mod radio;
mod resizable;
mod select;
mod slider;
mod switch;
mod table;
mod tabs;
mod time;
mod toast;
mod toggle;
mod tree;

/// The code view under [`Editor`], for what the component has no prop for.
#[cfg(feature = "editor")]
pub use stencil_code as code;
use stencil_ui::{Document, EventKind, NodeId};

#[cfg(feature = "editor")]
pub use self::editor::{Editor, EditorChange, EditorState};
pub use self::{
	avatar::{Avatar, AvatarState},
	button::{Button, ButtonState},
	calendar::{
		Calendar, CalendarChange, CalendarState, Date, DatePicker, DatePickerChange, DatePickerState,
	},
	checkbox::{Checkbox, CheckboxChange, CheckboxState, Checked},
	collapsible::{
		Accordion, AccordionChange, AccordionState, Collapsible, CollapsibleChange, CollapsiblePanel,
		CollapsibleState, CollapsibleTrigger,
	},
	color::{Color, ColorError, ColorPicker, ColorPickerChange, ColorPickerState},
	combobox::{Combobox, ComboboxChange, ComboboxState},
	dialog::{Dialog, DialogChange, DialogKind, DialogState},
	grid::{GridArea, GridLayout, GridLayoutChange, GridLayoutState},
	hover::{HoverCard, HoverState, Tooltip},
	input::{
		Input, InputChange, NumberInput, NumberInputChange, NumberInputState, OtpInput,
		OtpInputChange, OtpInputState,
	},
	link::{Link, LinkOpen},
	nav::{NavStack, NavStackChange, NavStackState},
	pagination::{Pagination, PaginationChange, PaginationState},
	popover::{Align, Popover, PopoverChange, PopoverState},
	popup::{Popup, PopupDismiss, PopupState},
	progress::Progress,
	radio::{Radio, RadioGroup, RadioGroupChange, RadioGroupState, RadioState},
	resizable::{Resizable, ResizableChange, ResizablePanel, ResizableState},
	select::{Select, SelectChange, SelectOption, SelectState},
	slider::{Slider, SliderChange, SliderState},
	switch::{Switch, SwitchChange, SwitchState},
	table::{Table, TableColumn, TableSort, TableSortChange, TableState},
	tabs::{Tab, TabList, TabPanel, Tabs, TabsChange, TabsState},
	time::{Time, TimeField, TimeFieldChange, TimeFieldState, TimeSegment},
	toast::{Toast, ToastAction, Toasts, ToastsState},
	toggle::{Toggle, ToggleChange, ToggleGroup, ToggleGroupChange, ToggleGroupState, ToggleState},
	tree::{Tree, TreeChange, TreeItem, TreeState},
};

/// Keeps clicks from a disabled `button` and everything inside it: the engine
/// takes a disabled button out of the focus order but still clicks it.
fn ignore_clicks_when_disabled(doc: &mut Document, button: NodeId) {
	doc.on_capture(button, EventKind::Click, move |doc, ev| {
		if doc.attr(button, "disabled").is_some() {
			ev.prevent();
			ev.stop();
		}
	});
}

/// Sets `node`'s accessible name, or leaves it to its content.
fn set_label(doc: &mut Document, node: NodeId, label: Option<&str>) {
	match label {
		Some(label) => doc.set_attr(node, "aria-label", label.to_owned()),
		None => doc.remove_attr(node, "aria-label"),
	}
}

/// An ARIA state, which spells out `false` where an HTML attribute is absent.
const fn aria(on: bool) -> &'static str {
	if on { "true" } else { "false" }
}
