//! A made-up market: deterministic, one step per second, prices in cents.

use std::collections::VecDeque;

/// Seconds since midnight when trading opens (09:30).
const OPEN: u32 = 9 * 3600 + 30 * 60;
/// Seconds since midnight when the gallery opens (10:12).
const START: u32 = 10 * 3600 + 12 * 60;
/// Minutes kept of the session before; a multiple of every candle's minutes,
/// so candles start on the clock's own marks.
const HISTORY: usize = 240;
/// Days kept before today.
const DAYS: usize = 120;
/// Price levels on each side of the book.
pub const LEVELS: usize = 12;
/// Trades kept per stock.
const TAPE: usize = 40;
/// Shares from which a trade is a block.
pub const BLOCK: u32 = 8_000;

const LISTINGS: [(&str, &str, &str, i64); 22] = [
	("ORBX", "Orbex Freight", "Industrials", 4_820),
	("KLPW", "Kelpwise Foods", "Consumer", 2_135),
	("VLTG", "Voltgrid Energy", "Utilities", 11_260),
	("LUMO", "Lumora Optics", "Technology", 23_641),
	("BRXH", "Brixhill Homes", "Real estate", 6_790),
	("QBFG", "Qubit Forge", "Technology", 1_842),
	("FRNH", "Fernhollow Pharma", "Health care", 9_105),
	("HLRB", "Halo Robotics", "Industrials", 15_480),
	("MNTP", "Mintpath Payments", "Financials", 7_315),
	("CRGM", "Cragmoor Mining", "Materials", 3_360),
	("TDWS", "Tidewell Shipping", "Industrials", 2_690),
	("NVSM", "Novasem Devices", "Technology", 41_232),
	("PLMR", "Palmer Rail", "Industrials", 5_987),
	("SKYL", "Skylark Air", "Industrials", 3_874),
	("GRNT", "Granite Mutual", "Financials", 8_812),
	("AQFR", "Aquifer Water", "Utilities", 4_409),
	("ZNTH", "Zenith Media", "Communication", 12_950),
	("OAKV", "Oakvale Retail", "Consumer", 6_128),
	("PXLW", "Pixelwright", "Technology", 18_377),
	("HRBR", "Harbor Trust", "Financials", 5_244),
	("SLTE", "Slate Cement", "Materials", 2_918),
	("WVLN", "Wavelane Telecom", "Communication", 3_562),
];

/// A small xorshift generator: the same market on every platform.
struct Rng(u64);

impl Rng {
	const fn next(&mut self) -> u64 {
		self.0 ^= self.0 << 13;
		self.0 ^= self.0 >> 7;
		self.0 ^= self.0 << 17;
		self.0
	}

	/// A number under `n`.
	const fn below(&mut self, n: u64) -> u64 {
		(self.next() >> 16) % n
	}

	/// A number from `-n` to `n`, those near zero likelier.
	const fn swing(&mut self, n: i64) -> i64 {
		self.below(n as u64 + 1) as i64 - self.below(n as u64 + 1) as i64
	}
}

/// What traded over a minute, a longer candle or a day.
#[derive(Clone, Copy, Debug)]
pub struct Bar {
	pub open:     i64,
	pub high:     i64,
	pub low:      i64,
	pub close:    i64,
	pub volume:   u64,
	/// Cents that changed hands.
	pub turnover: i64,
}

impl Bar {
	const fn flat(price: i64) -> Self {
		Self { open: price, high: price, low: price, close: price, volume: 0, turnover: 0 }
	}

	fn trade(&mut self, price: i64, size: u32) {
		self.high = self.high.max(price);
		self.low = self.low.min(price);
		self.close = price;
		self.volume += u64::from(size);
		self.turnover += price * i64::from(size);
	}

	fn join(bars: &[Self]) -> Self {
		let mut all = bars[0];
		for bar in &bars[1..] {
			all.high = all.high.max(bar.high);
			all.low = all.low.min(bar.low);
			all.close = bar.close;
			all.volume += bar.volume;
			all.turnover += bar.turnover;
		}
		all
	}
}

#[derive(Clone, Copy)]
pub struct Trade {
	/// Seconds since midnight.
	pub at:    u32,
	pub price: i64,
	pub size:  u32,
	/// The buyer took the ask.
	pub buy:   bool,
}

/// What the chart shows.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Period {
	Intraday,
	Minutes(usize),
	Day,
}

pub struct Stock {
	pub symbol:     &'static str,
	pub name:       &'static str,
	pub sector:     &'static str,
	pub prev_close: i64,
	/// Today's minutes, from the open.
	pub today:      Vec<Bar>,
	/// The minutes of the session before.
	history:        Vec<Bar>,
	/// The days before today.
	days:           Vec<Bar>,
	/// The best bid; the ask is a cent above.
	pub bid:        i64,
	/// Shares at each level, the best first.
	pub bids:       [u32; LEVELS],
	pub asks:       [u32; LEVELS],
	/// The latest trades, the newest first.
	pub tape:       VecDeque<Trade>,
}

/// `count` bars whose last closes at `end`, each moving up to `1/calm`.
fn walk(rng: &mut Rng, end: i64, count: usize, calm: i64, volume: u64) -> Vec<Bar> {
	let mut close = end;
	let mut bars: Vec<Bar> = (0..count)
		.map(|_| {
			let reach = (close / calm).max(2);
			let open = (close + rng.swing(reach)).max(100);
			let bar = Bar {
				open,
				high: open.max(close) + rng.below(reach as u64) as i64 / 2,
				low: open.min(close) - rng.below(reach as u64) as i64 / 2,
				close,
				volume: volume / 2 + rng.below(volume),
				turnover: 0,
			};
			close = open;
			Bar { turnover: (bar.open + bar.close) / 2 * bar.volume as i64, ..bar }
		})
		.collect();
	bars.reverse();
	bars
}

impl Stock {
	fn new(
		rng: &mut Rng,
		(symbol, name, sector, prev_close): (&'static str, &'static str, &'static str, i64),
	) -> Self {
		let mut stock = Self {
			symbol,
			name,
			sector,
			prev_close,
			today: vec![Bar::flat(prev_close + rng.swing(prev_close / 150))],
			history: walk(rng, prev_close, HISTORY, 900, 1_500),
			days: walk(rng, prev_close, DAYS, 60, 900_000),
			bid: 0,
			bids: [0; LEVELS],
			asks: [0; LEVELS],
			tape: VecDeque::with_capacity(TAPE + 1),
		};
		stock.bid = stock.today[0].open;
		for size in stock.bids.iter_mut().chain(&mut stock.asks) {
			*size = 100 * (2 + rng.below(90) as u32);
		}
		for at in (OPEN..START).step_by(5) {
			stock.step(rng, at);
		}
		stock
	}

	pub fn price(&self) -> i64 {
		self.day().close
	}

	/// The change since yesterday's close, in cents.
	pub fn change(&self) -> i64 {
		self.price() - self.prev_close
	}

	/// The change since yesterday's close, in percent.
	pub fn change_percent(&self) -> f64 {
		percent(self.price(), self.prev_close)
	}

	/// Today so far.
	pub fn day(&self) -> Bar {
		Bar::join(&self.today)
	}

	/// The average price paid up to each of today's minutes.
	pub fn averages(&self) -> Vec<i64> {
		let (mut volume, mut turnover) = (0, 0);
		self
			.today
			.iter()
			.map(|bar| {
				volume += bar.volume as i64;
				turnover += bar.turnover;
				if volume == 0 { bar.close } else { turnover / volume }
			})
			.collect()
	}

	/// The lowest and highest price of the last `days`, today included.
	pub fn range(&self, days: usize) -> (i64, i64) {
		let today = self.day();
		self.days[self.days.len() + 1 - days..]
			.iter()
			.fold((today.low, today.high), |(low, high), day| (low.min(day.low), high.max(day.high)))
	}

	/// The bars `period` shows, at most `limit`, the newest last.
	pub fn bars(&self, period: Period, limit: usize) -> Vec<Bar> {
		let mut bars: Vec<Bar> = match period {
			Period::Intraday => return self.today.clone(),
			Period::Minutes(n) => {
				let minutes: Vec<Bar> = self.history.iter().chain(&self.today).copied().collect();
				minutes.chunks(n).map(Bar::join).collect()
			},
			Period::Day => self.days.iter().copied().chain([self.day()]).collect(),
		};
		bars.drain(..bars.len().saturating_sub(limit));
		bars
	}

	/// The second `at`: the quote may move, and up to three trades print.
	fn step(&mut self, rng: &mut Rng, at: u32) {
		let minute = ((at - OPEN) / 60) as usize;
		while self.today.len() <= minute {
			self.today.push(Bar::flat(self.price()));
		}
		if rng.below(3) == 0 {
			self.bid = (self.bid + rng.swing((self.bid / 700).max(1))).max(100);
		}
		for size in self.bids.iter_mut().chain(&mut self.asks) {
			if rng.below(4) == 0 {
				*size = 100 * (2 + rng.below(90) as u32);
			}
		}
		for _ in 0..rng.below(4) {
			let buy = rng.below(2) == 0;
			let size = if rng.below(60) == 0 {
				BLOCK + 100 * rng.below(60) as u32
			} else {
				100 * (1 + rng.below(18) as u32)
			};
			let price = self.bid + i64::from(buy);
			self.today[minute].trade(price, size);
			self.tape.push_front(Trade { at, price, size, buy });
			self.tape.truncate(TAPE);
		}
	}
}

pub struct Market {
	rng:        Rng,
	/// Seconds since midnight.
	pub clock:  u32,
	pub stocks: Vec<Stock>,
}

impl Market {
	pub fn new() -> Self {
		let mut rng = Rng(0x9e37_79b9_7f4a_7c15);
		let stocks = LISTINGS.map(|listing| Stock::new(&mut rng, listing)).into();
		Self { rng, clock: START, stocks }
	}

	/// Moves the clock on by a second.
	pub fn step(&mut self) {
		self.clock += 1;
		for stock in &mut self.stocks {
			stock.step(&mut self.rng, self.clock);
		}
	}

	/// The market as one number, and its change today in percent: every stock
	/// weighs the same.
	pub fn composite(&self) -> (f64, f64) {
		let sum: f64 = self.stocks.iter().map(Stock::change_percent).sum();
		let change = sum / self.stocks.len() as f64;
		(4_120.0 * (1.0 + change / 100.0), change)
	}
}

/// How far `price` is above `base`, in percent.
pub fn percent(price: i64, base: i64) -> f64 {
	(price - base) as f64 * 100.0 / base as f64
}

/// `47.63`, `-0.57`.
pub fn money(cents: i64) -> String {
	let sign = if cents < 0 { "-" } else { "" };
	format!("{sign}{}.{:02}", cents.abs() / 100, cents.abs() % 100)
}

/// `900`, `13.0K`, `1.2M`.
pub fn compact(n: u64) -> String {
	match n {
		0..10_000 => n.to_string(),
		10_000..1_000_000 => format!("{:.1}K", n as f64 / 1e3),
		_ => format!("{:.1}M", n as f64 / 1e6),
	}
}

/// `10:12:16`.
pub fn time(at: u32) -> String {
	format!("{}:{:02}", minute(at / 60), at % 60)
}

/// `10:12`, of minutes since midnight.
pub fn minute(at: u32) -> String {
	format!("{:02}:{:02}", at / 60, at % 60)
}

/// The clock's reading `index` minutes after the open.
pub fn session_minute(index: usize) -> String {
	minute(OPEN / 60 + index as u32)
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn bars_hold_their_prices_through_an_hour_of_trading() {
		let mut market = Market::new();
		for _ in 0..3_600 {
			market.step();
		}
		for stock in &market.stocks {
			for period in [Period::Intraday, Period::Minutes(1), Period::Minutes(15), Period::Day] {
				let bars = stock.bars(period, usize::MAX);
				assert!(bars.iter().all(|bar| {
					bar.low <= bar.open.min(bar.close) && bar.high >= bar.open.max(bar.close) && bar.low > 0
				}));
				assert_eq!(bars.last().map(|bar| bar.close), Some(stock.price()), "{}", stock.symbol);
			}
			assert_eq!(stock.today.len(), 103, "a bar for each minute since the open");
			assert_eq!(stock.tape.len(), TAPE);
		}
	}

	#[test]
	fn longer_ranges_contain_shorter_ones() {
		for stock in Market::new().stocks {
			let ranges = [5, 20, 60, 120].map(|days| stock.range(days));
			assert!(ranges.is_sorted_by(|a, b| b.0 <= a.0 && b.1 >= a.1));
		}
	}

	#[test]
	fn numbers_read_as_the_page_shows_them() {
		assert_eq!([money(4_763), money(-57), money(5)], ["47.63", "-0.57", "0.05"]);
		assert_eq!([compact(900), compact(13_000), compact(1_240_000)], ["900", "13.0K", "1.2M"]);
		assert_eq!(time(START + 16), "10:12:16");
	}
}
