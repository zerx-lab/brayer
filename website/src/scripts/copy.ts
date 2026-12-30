// Copy buttons on code blocks. Markdown's blocks get theirs here; the Code
// component brings its own.
const { copied = "", copyFailed = "", copy: copyLabel = "" } = document.body.dataset;
const template = document.querySelector<HTMLTemplateElement>("#copy-template");

document.querySelectorAll<HTMLPreElement>(".prose pre").forEach((pre, i) => {
	const code = pre.querySelector("code");
	if (!template || !code) return;
	code.id ||= `code-${i}`;
	const box = document.createElement("div");
	box.className = "code";
	pre.replaceWith(box);
	const controls = template.content.cloneNode(true) as DocumentFragment;
	const button = controls.querySelector("button");
	button?.setAttribute("commandfor", code.id);
	button?.setAttribute("aria-label", copyLabel);
	box.append(controls, pre);
});

const timers = new WeakMap<Element, number>();

async function copy(button: Element, target: HTMLElement) {
	let ok = true;
	try {
		await navigator.clipboard.writeText(target.innerText.trim());
	} catch {
		ok = false;
	}
	const tip = button.nextElementSibling as HTMLElement;
	clearTimeout(timers.get(button));
	button.toggleAttribute("data-copied", ok);
	button.toggleAttribute("data-failed", !ok);
	tip.textContent = "";
	requestAnimationFrame(() => {
		tip.textContent = ok ? copied : copyFailed;
	});
	timers.set(
		button,
		window.setTimeout(() => {
			button.removeAttribute("data-copied");
			button.removeAttribute("data-failed");
			tip.textContent = "";
		}, 2000),
	);
}

if ("CommandEvent" in window) {
	// `command` does not bubble: it is caught on the way down.
	document.addEventListener(
		"command",
		event => {
			const { command, source } = event as Event & { command: string; source: Element };
			if (command === "--copy") void copy(source, event.target as HTMLElement);
		},
		true,
	);
} else {
	document.addEventListener("click", event => {
		const button = (event.target as Element).closest('button[command="--copy"]');
		const target = document.getElementById(button?.getAttribute("commandfor") ?? "");
		if (button && target) void copy(button, target);
	});
}

export {};
