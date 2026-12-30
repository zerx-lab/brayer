//! The charts' geometry as SVG path data; the page's markup draws it.

use std::fmt::Write;

use super::market::{Bar, LEVELS, Period, Stock, money, percent, session_minute};

/// Room right of the plot for the price scale.
const SCALE: f32 = 58.0;
/// Room under the plot for the times.
const TIMES: f32 = 20.0;
/// The volume bars' height.
const VOLUME: f32 = 44.0;
/// Horizontal rules.
const RULES: usize = 5;
/// The narrowest a candle gets, its gap included.
const CANDLE: f32 = 7.0;

/// Everything [`Chart::new`] places, in the chart box's pixels.
#[derive(Default)]
pub struct Chart {
	pub grid:        String,
	/// Yesterday's close.
	pub base:        String,
	pub line:        String,
	pub area:        String,
	pub averages:    String,
	/// Candles that closed up and down.
	pub up:          String,
	pub down:        String,
	pub volume_up:   String,
	pub volume_down: String,
	/// The line through the bar under the pointer.
	pub cross:       String,
	/// The rules' heights and labels.
	pub scale:       Vec<(f32, String)>,
	pub times:       Vec<(f32, String)>,
	/// The height of the last price.
	pub last:        f32,
	/// The time of the bar under the pointer.
	pub at:          Option<String>,
	/// The figures of the bar under the pointer, else of the last.
	pub price:       i64,
	pub average:     i64,
	pub volume:      u64,
}

/// Maps prices onto heights: `high` at the top.
struct Prices {
	low:    f32,
	high:   f32,
	top:    f32,
	height: f32,
}

impl Prices {
	fn y(&self, price: i64) -> f32 {
		self.top + (self.high - price as f32) / (self.high - self.low) * self.height
	}

	fn at(&self, y: f32) -> i64 {
		(self.high - (y - self.top) / self.height * (self.high - self.low)) as i64
	}
}

/// A line through `points`.
fn polyline(points: impl IntoIterator<Item = (f32, f32)>) -> String {
	let mut path = String::new();
	for (x, y) in points {
		let to = if path.is_empty() { 'M' } else { 'L' };
		let _ = write!(path, "{to}{x:.1} {y:.1}");
	}
	path
}

/// Appends a rectangle.
fn rect(path: &mut String, x: f32, y: f32, width: f32, height: f32) {
	let _ = write!(path, "M{x:.1} {y:.1}h{width:.1}v{height:.1}h-{width:.1}z");
}

impl Chart {
	pub fn new(
		stock: &Stock,
		period: Period,
		width: f32,
		height: f32,
		hover: Option<f32>,
	) -> Self {
		let intraday = period == Period::Intraday;
		let plot = (width - SCALE).max(CANDLE);
		let bars = stock.bars(period, (plot / CANDLE) as usize);
		let averages = if intraday { stock.averages() } else { Vec::new() };
		// Today's line leaves room for the minutes to come; candles fill the
		// plot from the right.
		let slots = if intraday { (bars.len() + 20).next_multiple_of(30) } else { bars.len() };
		let step = if intraday { plot / slots as f32 } else { (plot / slots as f32).min(14.0) };
		let left = if intraday { 0.0 } else { plot - step * slots as f32 };
		let x = |i: usize| left + (i as f32 + 0.5) * step;

		let shown = bars.iter().flat_map(|bar: &Bar| {
			if intraday { [bar.close, bar.close] } else { [bar.low, bar.high] }
		});
		let shown = shown.chain(averages.iter().copied()).chain(intraday.then_some(stock.prev_close));
		let (low, high) = shown.fold((i64::MAX, i64::MIN), |(low, high), price| {
			(low.min(price), high.max(price))
		});
		let room = (high - low).max(4) as f32 * 0.06;
		let floor = height - TIMES;
		let prices = Prices {
			low:    low as f32 - room,
			high:   high as f32 + room,
			top:    6.0,
			height: (floor - VOLUME - 18.0).max(10.0),
		};

		let picked = hover
			.filter(|&at| at < plot)
			.map(|at| (((at - left) / step).max(0.0) as usize).min(bars.len() - 1));
		let focus = picked.unwrap_or(bars.len() - 1);
		let mut chart = Self {
			last: prices.y(stock.price()),
			price: bars[focus].close,
			average: averages.get(focus).copied().unwrap_or_default(),
			volume: bars[focus].volume,
			..Self::default()
		};
		if let Some(i) = picked {
			chart.cross = format!("M{0:.1} 0V{floor:.1}", x(i));
			chart.at = Some(match period {
				Period::Intraday => session_minute(i),
				Period::Minutes(n) => format!("{} min ago", (bars.len() - 1 - i) * n),
				Period::Day => format!("{} days ago", bars.len() - 1 - i),
			});
		}

		for i in 0..RULES {
			let y = prices.top + prices.height * i as f32 / (RULES - 1) as f32;
			let _ = write!(chart.grid, "M0 {y:.1}H{plot:.1}");
			let price = prices.at(y);
			chart.scale.push((y, if intraday {
				format!("{:+.2}%", percent(price, stock.prev_close))
			} else {
				money(price)
			}));
		}

		if intraday {
			chart.base = format!("M0 {0:.1}H{plot:.1}", prices.y(stock.prev_close));
			chart.line = polyline(bars.iter().enumerate().map(|(i, bar)| (x(i), prices.y(bar.close))));
			let bottom = prices.top + prices.height;
			chart.area = format!(
				"{}L{:.1} {bottom:.1}L{:.1} {bottom:.1}Z",
				chart.line,
				x(bars.len() - 1),
				x(0)
			);
			chart.averages =
				polyline(averages.iter().enumerate().map(|(i, &price)| (x(i), prices.y(price))));
			for i in [0, slots / 2, slots] {
				chart.times.push((i as f32 * step, session_minute(i)));
			}
		}

		let most = bars.iter().map(|bar| bar.volume).max().unwrap_or(0).max(1) as f32;
		let body = (step * 0.7).max(1.0);
		for (i, bar) in bars.iter().enumerate() {
			let rises = bar.close >= bar.open;
			let tall = bar.volume as f32 / most * VOLUME;
			let volumes = if rises { &mut chart.volume_up } else { &mut chart.volume_down };
			rect(volumes, x(i) - body / 2.0, floor - tall, body, tall);
			if !intraday {
				let candles = if rises { &mut chart.up } else { &mut chart.down };
				let (top, bottom) =
					(prices.y(bar.open.max(bar.close)), prices.y(bar.open.min(bar.close)));
				let _ =
					write!(candles, "M{0:.1} {1:.1}V{2:.1}", x(i), prices.y(bar.high), prices.y(bar.low));
				rect(candles, x(i) - body / 2.0, top, body, (bottom - top).max(0.5));
			}
		}
		chart
	}
}

/// A stock's day in a list row.
pub struct Spark {
	pub line: String,
	pub area: String,
}

pub fn spark(stock: &Stock, width: f32, height: f32) -> Spark {
	let bars = &stock.today;
	let day = stock.day();
	let prices =
		Prices { low: day.low as f32 - 1.0, high: day.high as f32 + 1.0, top: 2.0, height: height - 4.0 };
	let step = width / (bars.len() - 1).max(1) as f32;
	let line =
		polyline(bars.iter().enumerate().map(|(i, bar)| (i as f32 * step, prices.y(bar.close))));
	let area = format!("{line}L{width:.1} {height:.1}L0 {height:.1}Z");
	Spark { line, area }
}

/// The shares on offer up to each price: bids falling from the left to the
/// middle, asks rising from it.
pub fn depth(stock: &Stock, width: f32, height: f32) -> (String, String) {
	let total = |sizes: &[u32; LEVELS]| sizes.iter().sum::<u32>();
	let most = total(&stock.bids).max(total(&stock.asks)) as f32;
	let middle = width / 2.0;
	let step = middle / LEVELS as f32;
	let side = |sizes: &[u32; LEVELS], way: f32| {
		let mut path = format!("M{middle:.1} {height:.1}");
		let mut sum = 0;
		for (i, size) in sizes.iter().enumerate() {
			sum += size;
			let y = height - sum as f32 / most * (height - 4.0);
			let _ = write!(path, "V{y:.1}H{:.1}", middle + way * step * (i + 1) as f32);
		}
		let _ = write!(path, "V{height:.1}Z");
		path
	};
	(side(&stock.bids, -1.0), side(&stock.asks, 1.0))
}
