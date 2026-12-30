// Swaps a demo's screenshot for the running gallery once the mouse has rested
// on it, or at the press of its button. It is a large download, so a mouse
// that only passes by starts nothing.
const dwell = 2000;
const canRun = "gpu" in navigator;
const saveData = (navigator as Navigator & { connection?: { saveData?: boolean } }).connection?.saveData ?? false;

for (const demo of document.querySelectorAll<HTMLElement>(".demo")) {
	const stage = demo.querySelector<HTMLElement>(".stage");
	const button = demo.querySelector("button");
	const label = demo.querySelector(".label");
	const status = demo.querySelector('[role="status"]');
	const hint = demo.querySelector(".hint-text");
	if (!stage || !button || !label || !status || !hint) continue;
	const {
		src = "",
		title = "",
		run = "",
		stop = "",
		soon = "",
		loading = "",
		live = "",
		noGpu = "",
		insecure = "",
	} = demo.dataset;
	const note = status.textContent;
	let timer = 0;
	let frame: HTMLIFrameElement | undefined;
	// Closing the demo is a choice the mouse must not undo.
	let onHover = canRun && !saveData;
	stage.style.setProperty("--dwell", `${dwell}ms`);

	/** Back to the screenshot, with `text` in the title bar. */
	const reset = (text: string | null) => {
		frame?.remove();
		frame = undefined;
		delete demo.dataset.state;
		label.textContent = run;
		status.textContent = text;
	};

	const start = (byHover: boolean) => {
		window.clearTimeout(timer);
		const opened = document.createElement("iframe");
		frame = opened;
		Object.assign(opened, { src, title });
		// The picture's height, so that nothing below moves.
		opened.style.height = `${stage.clientHeight}px`;
		demo.dataset.state = "loading";
		label.textContent = stop;
		hint.textContent = status.textContent = loading;

		opened.addEventListener("load", () => {
			const page = opened.contentDocument;
			const view = opened.contentWindow;
			if (!page || !view) return;
			if (byHover) {
				// Until a press inside, the wheel goes on scrolling the site.
				const pass = (event: Event) => event.stopImmediatePropagation();
				const roots = [page.documentElement, page.body];
				view.addEventListener("wheel", pass, true);
				for (const root of roots) root.style.overscrollBehavior = "auto";
				view.addEventListener(
					"pointerdown",
					() => {
						view.removeEventListener("wheel", pass, true);
						for (const root of roots) root.style.overscrollBehavior = "";
					},
					{ capture: true, once: true },
				);
			}
			// The gallery's page removes its message once the app is mounted, and
			// changes it when that fails.
			const message = page.getElementById("status");
			const first = "Loading…";
			const check = () => {
				if (frame !== opened) return true;
				if (message?.isConnected && message.textContent === first) return false;
				if (message?.isConnected) {
					onHover = false;
					reset(message.textContent);
				} else {
					demo.dataset.state = "running";
					status.textContent = live;
					// The app takes the keyboard; it may only when it was asked for.
					if (byHover) opened.blur();
				}
				return true;
			};
			if (check()) return;
			const observer = new MutationObserver(() => {
				if (check()) observer.disconnect();
			});
			observer.observe(page.body, { childList: true, subtree: true, characterData: true });
		});
		stage.append(opened);
	};

	stage.addEventListener("pointerenter", event => {
		if (!onHover || frame || event.pointerType !== "mouse") return;
		demo.dataset.state = "waiting";
		hint.textContent = soon;
		timer = window.setTimeout(start, dwell, true);
	});
	stage.addEventListener("pointerleave", () => {
		window.clearTimeout(timer);
		if (!frame) delete demo.dataset.state;
	});

	button.addEventListener("click", () => {
		if (frame) {
			onHover = false;
			reset(note);
		} else if (canRun) {
			start(false);
		} else {
			status.textContent = window.isSecureContext ? noGpu : insecure;
		}
	});
}

export {};
