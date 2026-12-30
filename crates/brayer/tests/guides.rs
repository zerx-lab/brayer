//! What the website's guides claim about the framework, checked against the
//! revision this repository builds on.

use std::{
	fs,
	path::{Path, PathBuf},
};

use brayer::ui::Document;

fn root() -> PathBuf {
	Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Every file under `dir` with one of `extensions`, and its text.
fn files(dir: &Path, extensions: &[&str]) -> Vec<(PathBuf, String)> {
	let mut found = Vec::new();
	for entry in fs::read_dir(dir).expect("a directory") {
		let path = entry.expect("an entry").path();
		if path.is_dir() {
			found.extend(files(&path, extensions));
		} else if path
			.extension()
			.is_some_and(|ext| extensions.iter().any(|wanted| ext == *wanted))
		{
			let text = fs::read_to_string(&path).expect("UTF-8");
			found.push((path, text));
		}
	}
	found
}

fn guides() -> Vec<(PathBuf, String)> {
	files(&root().join("website/src/content/docs"), &["md", "mdx"])
}

fn ai_guides() -> Vec<(PathBuf, String)> {
	let mut guides = guides();
	guides.retain(|(path, _)| path.ends_with("ai.md"));
	assert!(!guides.is_empty(), "the AI guide has moved");
	guides
}

/// The `code spans` of `text`, which has no fenced blocks.
fn spans(text: &str) -> impl Iterator<Item = &str> {
	text.split('`').skip(1).step_by(2)
}

fn without_fences(text: &str) -> String {
	text.split("```").step_by(2).collect()
}

fn errors(css: &str) -> Vec<String> {
	Document::new()
		.add_sheet("guide", css)
		.iter()
		.map(ToString::to_string)
		.collect()
}

/// A sheet around what a guide's table shows: an at-rule's head or a
/// declaration.
fn sheet(shown: &str) -> Option<String> {
	if shown.starts_with('@') {
		Some(format!("{shown} {{ a {{ color: red }} }}"))
	} else {
		shown.contains(": ").then(|| format!("a {{ {shown} }}"))
	}
}

#[test]
fn css_examples_have_no_errors() {
	let mut checked = 0;
	for (path, text) in guides() {
		for block in text.split("```css\n").skip(1) {
			let css = block.split("```").next().expect("the block");
			assert_eq!(errors(css), [""; 0], "{}: {css}", path.display());
			checked += 1;
		}
	}
	assert!(checked > 0, "no CSS in the guides");
}

#[test]
fn css_the_ai_guide_rules_out_is_unsupported_and_its_replacement_works() {
	for (path, text) in ai_guides() {
		let mut checked = 0;
		for row in without_fences(&text).lines().filter(|line| line.starts_with("| `")) {
			let mut cells = row.split(" | ");
			let (wrong, right) = (cells.next().expect("a cell"), cells.next().expect("two cells"));
			for shown in spans(wrong) {
				let Some(css) = sheet(shown) else { continue };
				assert!(!errors(&css).is_empty(), "{}: `{shown}` works now", path.display());
				checked += 1;
			}
			for css in spans(right).filter_map(sheet) {
				assert_eq!(errors(&css), [""; 0], "{}: {css}", path.display());
			}
		}
		assert!(checked > 0, "{}: no table of unsupported CSS", path.display());
	}
}

/// The guide may only name API that this repository uses itself, so that a
/// renamed function fails here once the code follows it.
#[test]
fn names_in_the_ai_guide_are_in_use() {
	let mut code = String::new();
	for dir in ["crates/brayer/src", "crates/base/src", "examples"] {
		for (_, text) in files(&root().join(dir), &["rs"]) {
			code.push_str(&text);
		}
	}
	let facade = fs::read_to_string(root().join("crates/brayer/src/lib.rs")).expect("the facade");
	for (path, text) in ai_guides() {
		let mut checked = 0;
		for span in spans(&without_fences(&text)) {
			let name = span.split('(').next().expect("the name");
			let used = if let Some(module) = name.strip_prefix("brayer::").filter(|m| !m.contains("::")) {
				[format!("as {module};"), format!("as {module},")]
					.iter()
					.any(|export| facade.contains(export))
					|| facade.contains(&format!("{{self as {module}"))
			} else if name.contains("::") {
				code.contains(name)
			} else if let Some(member) = name
				.strip_prefix("doc.")
				.or_else(|| name.strip_prefix("wake."))
				.or_else(|| name.strip_prefix('.').filter(|_| span.contains('(')))
			{
				code.contains(&format!(".{member}"))
			} else {
				continue;
			};
			assert!(used, "{}: nothing here uses `{span}`", path.display());
			checked += 1;
		}
		assert!(checked > 0, "{}: names no API", path.display());
	}
}
