// The menu on small screens. Its scroll position is its state: a swipe, a tap
// beside it, the close button and Escape all scroll the sheet out, and the
// observer closes the dialog once it is gone.
const drawer = document.querySelector<HTMLDialogElement>("#drawer");
const open = document.querySelector<HTMLButtonElement>("#drawer-open");
const scroller = drawer?.querySelector<HTMLElement>(".scroller");
const sheet = drawer?.querySelector<HTMLElement>(".sheet");

if (drawer && open && scroller && sheet) {
	const slideOut = () => scroller.scrollTo({ left: scroller.offsetWidth, behavior: "auto" });

	open.addEventListener("click", () => {
		drawer.showModal();
		scroller.scrollTo({ left: 0, behavior: "auto" });
	});

	const visible = 1 / window.innerWidth;
	// Closed until the sheet has come in: the first report may precede the slide.
	let shown = false;
	new IntersectionObserver(
		entries => {
			const ratio = entries.at(-1)?.intersectionRatio ?? 0;
			if (ratio >= 0.99) {
				shown = true;
				open.setAttribute("aria-expanded", "true");
			} else if (ratio < visible && shown) {
				drawer.close();
			}
		},
		{ root: drawer, threshold: [visible, 0.99] },
	).observe(sheet);

	drawer.addEventListener("close", () => {
		shown = false;
		open.setAttribute("aria-expanded", "false");
	});
	drawer.addEventListener("click", event => {
		const target = event.target as Element;
		if (!sheet.contains(target) || target.closest("#drawer-close")) slideOut();
		// A link to a place on this page leaves the dialog open otherwise.
		else if (target.closest("a")) drawer.close();
	});
	drawer.addEventListener("cancel", event => {
		if (!event.cancelable) return;
		event.preventDefault();
		slideOut();
	});
	// The drawer has no button on wide screens.
	window.matchMedia("(min-width: 761px)").addEventListener("change", ({ matches }) => {
		if (matches && drawer.open) drawer.close();
	});
}

export {};
