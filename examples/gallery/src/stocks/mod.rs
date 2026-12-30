//! A trading screen over a made-up [`Market`], redrawn once a second.

mod chart;
mod market;

use std::{cell::RefCell, rc::Rc};

use brayer::{
	icons::Icon,
	kit::{
		Button, Dialog, NumberField, NumberRange, Segmented, SegmentedAction, Select, SelectAction,
		SelectOption, ToastLevel, form, toast_level,
	},
	ui::{Document, EventKind, NodeId, ui},
};

use self::{
	chart::Chart,
	market::{BLOCK, LEVELS, Market, Period, Stock, compact, money, percent, time},
};
use crate::pages::Page;

/// Which stocks the list shows.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Filter {
	All,
	Gainers,
	Losers,
	Active,
}

impl Filter {
	const ALL: [(Self, &'static str); 4] = [
		(Self::All, "All"),
		(Self::Gainers, "Gainers"),
		(Self::Losers, "Losers"),
		(Self::Active, "Active"),
	];

	/// The stocks shown, by index: the busiest ten for `Active`, else in
	/// listing order.
	fn pick(self, stocks: &[Stock]) -> Vec<usize> {
		let mut shown: Vec<usize> = (0..stocks.len())
			.filter(|&i| match self {
				Self::All | Self::Active => true,
				Self::Gainers => stocks[i].change() > 0,
				Self::Losers => stocks[i].change() < 0,
			})
			.collect();
		if self == Self::Active {
			shown.sort_by_key(|&i| std::cmp::Reverse(stocks[i].day().turnover));
			shown.truncate(10);
		}
		shown
	}
}

/// The containers the redraw patches.
#[derive(Clone, Copy, Default)]
struct Parts {
	root:   NodeId,
	index:  NodeId,
	list:   NodeId,
	quote:  NodeId,
	legend: NodeId,
	chart:  NodeId,
	ranges: NodeId,
	book:   NodeId,
	tape:   NodeId,
	depth:  NodeId,
}

struct View {
	market:   Market,
	selected: usize,
	filter:   Filter,
	period:   Period,
	/// Book levels shown on each side.
	levels:   usize,
	/// The chart's size, once laid out.
	size:     (f32, f32),
	/// Where the pointer is over the chart, from its left edge.
	hover:    Option<f32>,
	parts:    Parts,
}

impl View {
	fn stock(&self) -> &Stock {
		&self.market.stocks[self.selected]
	}
}

type Shared = Rc<RefCell<View>>;

/// The class coloring a change.
const fn tone(change: i64) -> &'static str {
	if change < 0 { "down" } else { "up" }
}

pub fn build(doc: &mut Document, view: NodeId, _page: &'static Page) {
	let mut parts = Parts::default();
	let [mut filters, mut back, mut trade, mut periods, mut levels] = [NodeId::default(); 5];
	ui!(retain doc, view =>
		<div class="stocks" ref={&mut parts.root}>
			<section class="st-list">
				<div class="st-index" ref={&mut parts.index}/>
				<div class="st-filters" ref={&mut filters}/>
				<div class="st-rows" ref={&mut parts.list}/>
			</section>
			<section class="st-main">
				<div class="st-top">
					<div class="st-back" ref={&mut back}/>
					<div class="st-quote" ref={&mut parts.quote}/>
					<div class="st-trade" ref={&mut trade}/>
				</div>
				<div class="st-chart-head">
					<div ref={&mut periods}/>
					<div class="st-legend" ref={&mut parts.legend}/>
				</div>
				<div class="st-chart" ref={&mut parts.chart}/>
				<div class="st-panel" ref={&mut parts.ranges}/>
			</section>
			<section class="st-side">
				<div class="st-panel">
					<div class="st-panel-head"><h2>"Order book"</h2><div ref={&mut levels}/></div>
					<div ref={&mut parts.book}/>
				</div>
				<div class="st-panel" ref={&mut parts.tape}/>
				<div class="st-panel" ref={&mut parts.depth}/>
			</section>
		</div>
	);
	let shared: Shared = Rc::new(RefCell::new(View {
		market: Market::new(),
		selected: 0,
		filter: Filter::All,
		period: Period::Intraday,
		levels: 5,
		size: (0.0, 0.0),
		hover: None,
		parts,
	}));

	// One listener for the list: its rows are patched every second.
	let state = Rc::clone(&shared);
	doc.on(parts.list, EventKind::Click, move |doc, ev| {
		let row = doc.closest(ev.target, ".st-row").and_then(|row| doc.attr(row, "id")?.text());
		let Some(symbol) = row.as_deref().and_then(|id| id.strip_prefix("stock-")) else {
			return;
		};
		let i = state.borrow().market.stocks.iter().position(|stock| stock.symbol == symbol);
		drop(row);
		select(doc, &state, i.expect("rows show listed stocks"));
	});

	let options = Filter::ALL.map(|(_, label)| (label.to_owned(), label.to_owned()));
	let filters = doc.mount_component::<Segmented>(
		filters,
		Segmented::default().class("mode-seg").options(options.into()).value("All"),
	);
	let state = Rc::clone(&shared);
	doc.on_action::<SegmentedAction>(filters, move |doc, action| {
		let SegmentedAction::Select(value) = action;
		if let Some((filter, _)) = Filter::ALL.into_iter().find(|(_, label)| label == value) {
			state.borrow_mut().filter = filter;
			draw_list(doc, &state);
		}
		true
	});

	let button = doc.mount_component::<Button>(
		back,
		Button::default().icon(Some(Icon::ArrowLeft)).label("Stocks").quiet(true),
	);
	doc.on(button, EventKind::Click, move |doc, _| doc.remove_class(parts.root, "detail"));

	for (label, buy) in [("Sell", false), ("Buy", true)] {
		let button =
			doc.mount_component::<Button>(trade, Button::default().label(label).accent(buy));
		doc.set_attr(button, "id", if buy { "buy" } else { "sell" });
		let state = Rc::clone(&shared);
		doc.on(button, EventKind::Click, move |doc, _| order(doc, &state, buy));
	}

	let choices = [
		("Intraday", Period::Intraday),
		("1m", Period::Minutes(1)),
		("5m", Period::Minutes(5)),
		("15m", Period::Minutes(15)),
		("1D", Period::Day),
	];
	let options = choices.map(|(label, _)| (label.to_owned(), label.to_owned()));
	let periods = doc.mount_component::<Segmented>(
		periods,
		Segmented::default().class("mode-seg").options(options.into()).value("Intraday"),
	);
	let state = Rc::clone(&shared);
	doc.on_action::<SegmentedAction>(periods, move |doc, action| {
		let SegmentedAction::Select(value) = action;
		if let Some((_, period)) = choices.into_iter().find(|(label, _)| label == value) {
			state.borrow_mut().period = period;
			draw_chart(doc, &state);
		}
		true
	});

	let options = [5, 10].map(|n| SelectOption::new(n.to_string(), format!("{n} levels")));
	let levels = doc.mount_component::<Select>(
		levels,
		Select::default().label("Levels").sm(true).options(options.into()).value("5".to_owned()),
	);
	let state = Rc::clone(&shared);
	doc.on_action::<SelectAction>(levels, move |doc, action| {
		let SelectAction::Change(value) = action;
		state.borrow_mut().levels = value.parse().expect("the options are numbers");
		draw_book(doc, &state);
		true
	});

	let state = Rc::clone(&shared);
	doc.observe_size(parts.chart, move |doc, _, size| {
		state.borrow_mut().size = (size.w, size.h);
		draw_chart(doc, &state);
	});
	let state = Rc::clone(&shared);
	doc.on(parts.chart, EventKind::PointerMove, move |doc, ev| {
		let left = doc.rect_now(parts.chart).raw().x;
		state.borrow_mut().hover = Some(ev.x - left);
		draw_chart(doc, &state);
	});
	let state = Rc::clone(&shared);
	doc.on(parts.chart, EventKind::PointerLeave, move |doc, _| {
		state.borrow_mut().hover = None;
		draw_chart(doc, &state);
	});

	draw(doc, &shared);
	schedule(doc, shared, parts.root);
}

/// Steps the market every second for as long as the page is mounted.
fn schedule(doc: &mut Document, state: Shared, root: NodeId) {
	doc.after_for(root, 1_000.0, move |doc| {
		state.borrow_mut().market.step();
		draw(doc, &state);
		schedule(doc, state, root);
	});
}

fn draw(doc: &mut Document, state: &Shared) {
	draw_list(doc, state);
	draw_quote(doc, state);
	draw_chart(doc, state);
	draw_ranges(doc, state);
	draw_book(doc, state);
	draw_tape(doc, state);
	draw_depth(doc, state);
}

fn draw_list(doc: &mut Document, state: &Shared) {
	let view = state.borrow();
	let (composite, change) = view.market.composite();
	let clock = time(view.market.clock);
	ui!(retain doc, view.parts.index =>
		<div class="st-index-row">
			<span class="dim">"Composite"</span>
			<strong>{format!("{composite:.2}")}</strong>
			<span class={if change < 0.0 { "down" } else { "up" }}>{format!("{change:+.2}%")}</span>
			<span id="clock" class="dim end">{clock}</span>
		</div>
	);
	let shown = view.filter.pick(&view.market.stocks);
	ui!(retain doc, view.parts.list =>
		<div role="listbox" aria-label="Stocks">
			for i in shown, key = i {
				<button id={format!("stock-{}", view.market.stocks[i].symbol)} class="st-row"
					class:on={i == view.selected} role="option"
					aria-selected={if i == view.selected { "true" } else { "false" }}>
					<span class="st-name">
						<strong>{view.market.stocks[i].symbol}</strong>
						<span class="dim">{view.market.stocks[i].name}</span>
					</span>
					<svg class={format!("st-spark {}", tone(view.market.stocks[i].change()))}
						viewBox="0 0 76 28" width="76" height="28" aria-hidden="true">
						<path d={chart::spark(&view.market.stocks[i], 76.0, 28.0).area} fill="currentColor"
							fill-opacity="0.12" stroke="none"/>
						<path d={chart::spark(&view.market.stocks[i], 76.0, 28.0).line} fill="none"
							stroke="currentColor" stroke-width="1.25" stroke-linejoin="round"/>
					</svg>
					<span class="st-last">
						<strong>{money(view.market.stocks[i].price())}</strong>
						<span class={tone(view.market.stocks[i].change())}>
							{format!("{:+.2}%", view.market.stocks[i].change_percent())}
						</span>
					</span>
				</button>
			}
		</div>
	);
}

/// Shows stock `i`; on a phone its page comes over the list.
fn select(doc: &mut Document, state: &Shared, i: usize) {
	let root = {
		let mut view = state.borrow_mut();
		view.selected = i;
		view.parts.root
	};
	doc.add_class(root, "detail");
	draw(doc, state);
}

fn draw_quote(doc: &mut Document, state: &Shared) {
	let view = state.borrow();
	let stock = view.stock();
	let day = stock.day();
	let average = *stock.averages().last().expect("trading has opened");
	let amplitude = (day.high - day.low) as f64 * 100.0 / stock.prev_close as f64;
	let place = (stock.price() - day.low) as f64 * 100.0 / (day.high - day.low).max(1) as f64;
	let facts = [
		("Open", money(day.open)),
		("Prev close", money(stock.prev_close)),
		("Avg price", money(average)),
		("Amplitude", format!("{amplitude:.2}%")),
		("Volume", compact(day.volume)),
	];
	ui!(retain doc, view.parts.quote =>
		<div>
			<div id="quote-symbol" class="st-title">
				<h1>{stock.symbol}</h1>
				<span class="dim">{stock.name}</span>
				<span class="dim end">{stock.sector}</span>
			</div>
			<div class={format!("st-price {}", tone(stock.change()))}>
				<strong>{money(stock.price())}</strong>
				<span>
					<b>{format!("{:+.2}%", stock.change_percent())}</b>
					<span>{format!("{}{} today", if stock.change() > 0 { "+" } else { "" }, money(stock.change()))}</span>
				</span>
			</div>
			<div class="st-day">
				<span class="dim">{format!("L {}", money(day.low))}</span>
				<div class="st-track">
					<i class={tone(stock.change())} style={format!("left:{place:.1}%")}/>
				</div>
				<span class="dim">{format!("H {}", money(day.high))}</span>
			</div>
			<div class="st-facts">
				for (label, value) in facts, key = label {
					<div><span class="dim">{label}</span><strong>{value}</strong></div>
				}
			</div>
		</div>
	);
}

fn draw_chart(doc: &mut Document, state: &Shared) {
	let view = state.borrow();
	let (width, height) = view.size;
	if width < 1.0 || height < 1.0 {
		return;
	}
	let stock = view.stock();
	let chart = Chart::new(stock, view.period, width, height, view.hover);
	let intraday = view.period == Period::Intraday;
	ui!(retain doc, view.parts.legend =>
		<div>
			if let Some(at) = &chart.at { <span class="dim">{at.as_str()}</span> }
			<span><i class={tone(stock.change())}/>"Price "<b>{money(chart.price)}</b></span>
			if intraday { <span><i class="avg"/>"Avg "<b>{money(chart.average)}</b></span> }
			<span><i class="vol"/>"Vol "<b>{compact(chart.volume)}</b></span>
		</div>
	);
	ui!(retain doc, view.parts.chart =>
		<div class="st-plot">
			<svg viewBox={format!("0 0 {width} {height}")} width={width.to_string()}
				height={height.to_string()} aria-label={format!("{} price chart", stock.symbol)}>
				<path class="grid" d={chart.grid.as_str()} fill="none" stroke="currentColor"/>
				<path class="base" d={chart.base.as_str()} fill="none" stroke="currentColor"
					stroke-dasharray="3 4"/>
				<path class="up vols" d={chart.volume_up.as_str()} fill="currentColor"/>
				<path class="down vols" d={chart.volume_down.as_str()} fill="currentColor"/>
				<path class={tone(stock.change())} d={chart.area.as_str()} fill="currentColor"
					fill-opacity="0.1"/>
				<path class={tone(stock.change())} d={chart.line.as_str()} fill="none"
					stroke="currentColor" stroke-width="1.5" stroke-linejoin="round"/>
				<path class="avg" d={chart.averages.as_str()} fill="none" stroke="currentColor"
					stroke-width="1.25" stroke-linejoin="round"/>
				<path class="up" d={chart.up.as_str()} fill="currentColor" stroke="currentColor"/>
				<path class="down" d={chart.down.as_str()} fill="currentColor" stroke="currentColor"/>
				<path class="cross" d={chart.cross.as_str()} fill="none" stroke="currentColor"
					stroke-dasharray="2 3"/>
			</svg>
			for (i, (y, label)) in chart.scale.iter().enumerate(), key = i {
				<span class="st-y dim" style={format!("top:{y:.1}px")}>{label.as_str()}</span>
			}
			for (i, (x, label)) in chart.times.iter().enumerate(), key = i {
				<span class="st-x dim" class:start={i == 0} style={format!("left:{x:.1}px")}>{label.as_str()}</span>
			}
			<span class={format!("st-tag {}", tone(stock.change()))}
				style={format!("top:{:.1}px", chart.last)}>{money(stock.price())}</span>
		</div>
	);
}

fn draw_ranges(doc: &mut Document, state: &Shared) {
	let view = state.borrow();
	let stock = view.stock();
	let spans = [5, 20, 60, 120].map(|days| (days, stock.range(days)));
	let (low, high) = spans[3].1;
	let place = |price: i64| (price - low) as f64 * 100.0 / (high - low).max(1) as f64;
	let last = place(stock.price());
	ui!(retain doc, view.parts.ranges =>
		<div>
			<div class="st-panel-head"><h2>"Ranges"</h2><span class="dim">"low → high"</span></div>
			for (days, (from, to)) in spans, key = days {
				<div class="st-range">
					<span class="dim">{format!("{days}d")}</span>
					<span class="dim num">{money(from)}</span>
					<div class="st-track">
						<b style={format!("left:{:.1}%;right:{:.1}%", place(from), 100.0 - place(to))}/>
						<i class="down" style={format!("left:{:.1}%", place(from))}/>
						<i class="up" style={format!("left:{:.1}%", place(to))}/>
						<em style={format!("left:{last:.1}%")}/>
					</div>
					<span class="dim num">{money(to)}</span>
				</div>
			}
		</div>
	);
}

fn draw_book(doc: &mut Document, state: &Shared) {
	let view = state.borrow();
	let stock = view.stock();
	let shown = view.levels;
	// Best first, with the shares up to and including each level.
	let side = |sizes: &[u32; LEVELS]| -> Vec<(usize, u32, u64)> {
		let mut total = 0;
		sizes[..shown]
			.iter()
			.enumerate()
			.map(|(i, &size)| {
				total += u64::from(size);
				(i, size, total)
			})
			.collect()
	};
	let (asks, bids) = (side(&stock.asks), side(&stock.bids));
	let (ask, bid) = (asks[shown - 1].2, bids[shown - 1].2);
	let share = bid as f64 * 100.0 / (ask + bid) as f64;
	let most = ask.max(bid) as f64;
	let row = asks
		.into_iter()
		.rev()
		.map(|(i, size, total)| (true, i, stock.bid + 1 + i as i64, size, total))
		.chain(
			bids
				.into_iter()
				.map(|(i, size, total)| (false, i, stock.bid - i as i64, size, total)),
		);
	ui!(retain doc, view.parts.book =>
		<div class="st-book">
			<div class="st-share"><i class="up" style={format!("width:{share:.1}%")}/><i class="down"/></div>
			<div class="st-share-text">
				<span class="up">{format!("Bid {share:.0}%")}</span>
				<span class="dim">"spread 0.01"</span>
				<span class="down">{format!("{:.0}% Ask", 100.0 - share)}</span>
			</div>
			<div class="st-level dim"><span>"Level"</span><span>"Price"</span><span>"Size"</span><span>"Total"</span></div>
			for (ask, i, price, size, total) in row, key = (ask, i) {
				<div class="st-level" class:first={!ask && i == 0}>
					<i class={if ask { "down" } else { "up" }}
						style={format!("width:{:.1}%", total as f64 * 80.0 / most)}/>
					<span class="dim">{format!("{}{}", if ask { "A" } else { "B" }, i + 1)}</span>
					<span class={tone(price - stock.prev_close)}>{money(price)}</span>
					<span>{compact(size.into())}</span>
					<span class="dim">{compact(total)}</span>
				</div>
			}
		</div>
	);
}

fn draw_tape(doc: &mut Document, state: &Shared) {
	let view = state.borrow();
	let stock = view.stock();
	let sum = |buy: bool| -> u64 {
		stock.tape.iter().filter(|trade| trade.buy == buy).map(|trade| u64::from(trade.size)).sum()
	};
	let blocks = stock.tape.iter().filter(|trade| trade.size >= BLOCK).count();
	ui!(retain doc, view.parts.tape =>
		<div>
			<div class="st-panel-head">
				<h2>"Time & sales"</h2>
				<span class="dim">{format!("blocks ≥ {BLOCK}")}</span>
			</div>
			<div class="st-legend">
				<span><i class="up"/>"At ask "<b>{compact(sum(true))}</b></span>
				<span><i class="down"/>"At bid "<b>{compact(sum(false))}</b></span>
				<span><i class="avg"/>"Blocks "<b>{blocks.to_string()}</b></span>
			</div>
			<div class="st-tape">
				for (i, trade) in stock.tape.iter().enumerate(), key = i {
					<div class="st-trade-row" class:block={trade.size >= BLOCK}>
						<span class="dim">{time(trade.at)}</span>
						<span class={if trade.buy { "up" } else { "down" }}>{money(trade.price)}</span>
						<span>{compact(trade.size.into())}</span>
					</div>
				}
			</div>
		</div>
	);
}

fn draw_depth(doc: &mut Document, state: &Shared) {
	let view = state.borrow();
	let (bids, asks) = chart::depth(view.stock(), 280.0, 72.0);
	ui!(retain doc, view.parts.depth =>
		<div>
			<div class="st-panel-head">
				<h2>"Depth"</h2>
				<span class="dim">{format!("±{LEVELS} ticks · cumulative")}</span>
			</div>
			<svg class="st-depth" viewBox="0 0 280 72" width="280" height="72" aria-hidden="true">
				<path class="up" d={bids} fill="currentColor" fill-opacity="0.16" stroke="currentColor"/>
				<path class="down" d={asks} fill="currentColor" fill-opacity="0.16" stroke="currentColor"/>
			</svg>
		</div>
	);
}

/// Asks for a quantity and fills the order at the quote it finds.
fn order(doc: &mut Document, state: &Shared, buy: bool) {
	let (symbol, name, quote) = {
		let view = state.borrow();
		let stock = view.stock();
		(stock.symbol, stock.name, stock.bid + i64::from(buy))
	};
	let verb = if buy { "Buy" } else { "Sell" };
	let quantity = Rc::new(std::cell::Cell::new(100_i64));
	let filled = Rc::clone(&quantity);
	let state = Rc::clone(state);
	let slot = Rc::new(std::cell::Cell::new(None));
	let own = Rc::clone(&slot);
	let app = doc.get_element_by_id("app").expect("the shell is mounted");
	let dialog = Dialog::new(format!("{verb} {symbol}"))
		.subtitle(format!("{name} · {} a share", money(quote)))
		.primary(verb, move |doc| {
			let price = {
				let view = state.borrow();
				let stock = view.market.stocks.iter().find(|stock| stock.symbol == symbol);
				stock.expect("listed").bid + i64::from(buy)
			};
			let n = filled.get();
			if let Some(dialog) = own.get() {
				brayer::kit::DialogHandle::close(dialog, doc);
			}
			let text = format!("{} {n} {symbol}", if buy { "Bought" } else { "Sold" });
			let change = percent(price, quote);
			let sub = format!("at {} ({change:+.2}% from the quote) · paper trade", money(price));
			toast_level(doc, ToastLevel::Success, &text, &sub);
		})
		.body(move |doc, body| {
			let rows = form::section(doc, body, None);
			let row = form::row(doc, rows, "Quantity");
			let field = doc.mount_component::<NumberField>(
				row.control,
				NumberField::<()>::default()
					.label("Quantity")
					.number(100)
					.unit("shares")
					.live(true)
					.stepper(true)
					.range(NumberRange { min: 1, max: 100_000, step: 100 }),
			);
			doc.on_action::<brayer::kit::NumberAction>(field, move |_, action| {
				if let brayer::kit::NumberAction::Int(n) = action {
					quantity.set(*n);
				}
				true
			});
			form::help(doc, body, "Fills at once at the best price. No real money moves.");
		})
		.open(doc, app);
	slot.set(Some(dialog));
}
