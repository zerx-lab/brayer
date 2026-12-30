// The appearance panel. The head script has applied the stored choice already;
// this keeps the page, the panel and other open tabs in step.
const meta = document.querySelector<HTMLMetaElement>('meta[name="color-scheme"]');
const panel = document.querySelector<HTMLFormElement>("#appearance");

/** Each setting's default, which is never stored. */
const defaults: Record<string, string> = { "color-scheme": "light dark", theme: "brayer" };

function apply(name: string, value: string) {
	if (name === "theme") document.documentElement.dataset.theme = value;
	else if (meta) meta.content = value;
	const choice = panel?.elements.namedItem(name);
	if (choice instanceof RadioNodeList) choice.value = value;
}

apply("theme", document.documentElement.dataset.theme ?? "brayer");
apply("color-scheme", meta?.content ?? "light dark");

panel?.addEventListener("change", event => {
	const { name, value } = event.target as HTMLInputElement;
	apply(name, value);
	try {
		if (value === defaults[name]) localStorage.removeItem(name);
		else localStorage.setItem(name, value);
	} catch {
		// Storage is blocked: the choice lasts as long as the page.
	}
});

window.addEventListener("storage", ({ key, newValue }) => {
	// A null key means everything was cleared.
	for (const [name, fallback] of Object.entries(defaults)) {
		if (key === null || key === name) apply(name, newValue ?? fallback);
	}
});

export {};
