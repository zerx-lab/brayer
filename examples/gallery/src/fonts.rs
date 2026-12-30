//! Fonts for the scripts the built-in faces lack. A browser offers a canvas no
//! installed fonts, so the web page fetches these when a character first needs
//! one, from `fonts/` beside it, where `tools/gallery.ts` puts them.

use std::sync::{Arc, Mutex, PoisonError};

use brayer::{prelude::Document, window::Wake};
use js_sys::Uint8Array;
use wasm_bindgen::{JsCast as _, JsValue};
use wasm_bindgen_futures::{JsFuture, spawn_local};
use web_sys::Response;

/// The file with the script of `ch`, by blocks: Han, kana, Hangul and their
/// punctuation in one, Arabic in the other.
fn file(ch: char) -> Option<&'static str> {
	match u32::from(ch) {
		0x1100..=0x11ff
		| 0x2e80..=0x9fff
		| 0xa960..=0xa97f
		| 0xac00..=0xd7ff
		| 0xf900..=0xfaff
		| 0xfe30..=0xfe4f
		| 0xff00..=0xffef => Some("cjk.otf"),
		0x0600..=0x06ff | 0x0750..=0x077f | 0x0870..=0x08ff | 0xfb50..=0xfdff | 0xfe70..=0xfeff => {
			Some("arabic.ttf")
		},
		_ => None,
	}
}

#[derive(Default)]
struct State {
	/// The files asked for: each loads once.
	asked:  Vec<&'static str>,
	/// Files loaded, waiting for [`Fonts::land`].
	landed: Vec<(&'static str, Vec<u8>)>,
	/// Wakes the window when a file lands.
	wake:   Wake,
}

#[derive(Clone, Default)]
pub struct Fonts(Arc<Mutex<State>>);

impl Fonts {
	/// Fetches fonts for the characters `doc` has none for.
	pub fn install(doc: &mut Document) -> Self {
		let fonts = Self::default();
		let missing = fonts.clone();
		doc.fonts.on_missing(move |ch| missing.want(ch));
		fonts
	}

	pub fn set_wake(&self, wake: Wake) {
		self.with(|state| state.wake = wake);
	}

	/// Registers the files loaded since the last call; the document shapes its
	/// text again with them.
	pub fn land(&self, doc: &mut Document) {
		for (file, bytes) in self.with(|state| std::mem::take(&mut state.landed)) {
			if let Err(error) = doc.fonts.add_fallback_data(file, bytes, 0) {
				warn(file, &error.to_string().into());
			}
		}
	}

	fn want(&self, ch: char) {
		let Some(file) = file(ch) else { return };
		let asked = self.with(|state| {
			let asked = state.asked.contains(&file);
			if !asked {
				state.asked.push(file);
			}
			asked
		});
		if asked {
			return;
		}
		let fonts = self.clone();
		spawn_local(async move {
			match fetch(file).await {
				Ok(bytes) => {
					let wake = fonts.with(|state| {
						state.landed.push((file, bytes));
						state.wake.clone()
					});
					wake.wake();
				},
				Err(error) => warn(file, &error),
			}
		});
	}

	fn with<T>(&self, f: impl FnOnce(&mut State) -> T) -> T {
		f(&mut self.0.lock().unwrap_or_else(PoisonError::into_inner))
	}
}

async fn fetch(file: &str) -> Result<Vec<u8>, JsValue> {
	let window = web_sys::window().ok_or("no window")?;
	let response = JsFuture::from(window.fetch_with_str(&format!("fonts/{file}"))).await?;
	let response: Response = response.dyn_into()?;
	if !response.ok() {
		return Err(format!("the server answered {}", response.status()).into());
	}
	let buffer = JsFuture::from(response.array_buffer()?).await?;
	Ok(Uint8Array::new(&buffer).to_vec())
}

fn warn(file: &str, error: &JsValue) {
	web_sys::console::warn_2(&format!("fonts/{file} did not load:").into(), error);
}
