// Remembers the language picked through a link; the head script prefers it to
// the system's.
function remember(event: MouseEvent) {
	const link = (event.target as Element).closest<HTMLAnchorElement>("a[hreflang]");
	if (!link) return;
	try {
		localStorage.setItem("language", link.hreflang);
	} catch {
		// Storage is blocked: the head script leaves every page as it is.
	}
}

document.addEventListener("click", remember);
// The middle button opens a new tab without a click event.
document.addEventListener("auxclick", remember);

export {};
