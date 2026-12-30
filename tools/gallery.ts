// Builds examples/gallery for the web, the iOS simulator or Android.
//
//   bun tools/gallery.ts <web|ios|android> [--run] [--release]
//
// --run serves the page, or installs and opens the app on the booted (else the
// first) iPhone simulator or the connected Android device. The web build is
// always a release build: an unoptimized module is too large to load.
import { $ } from "bun";
import { cp, mkdir, rm } from "node:fs/promises";
import { basename, dirname, join } from "node:path";
import subsetFont from "subset-font";

type Package = { name: string; version: string; manifest_path: string };

const root = dirname(import.meta.dir);
const source = join(root, "examples/gallery");
const id = "com.zerxlab.brayer.gallery";
$.cwd(root);

const [platform, ...flags] = process.argv.slice(2);
const unknown = flags.filter(flag => !["--run", "--release"].includes(flag));
if (unknown.length > 0) throw new Error(`unknown argument ${unknown.join(" ")}`);
const run = flags.includes("--run");
const release = flags.includes("--release") || platform === "web";
const profile = release ? "release" : "debug";
const profileFlags = release ? ["--release"] : [];

const metadata: { packages: Package[]; target_directory: string } =
	await $`cargo metadata --format-version 1 --locked`.quiet().json();
const target = metadata.target_directory;
const out = join(target, "gallery", platform ?? "");

function crate(name: string): Package {
	const found = metadata.packages.find(p => p.name === name);
	if (!found) throw new Error(`${name} is not in Cargo.lock`);
	return found;
}
const version = crate("gallery").version;

async function fill(template: string, to: string) {
	const [major = 0, minor = 0, patch = 0] = version.split(".").map(Number);
	const text = await Bun.file(join(source, template)).text();
	const code = major * 10_000 + minor * 100 + patch;
	await Bun.write(to, text.replaceAll("@VERSION@", version).replaceAll("@VERSION_CODE@", String(code)));
}

/** The wasm-bindgen CLI of exactly the version in Cargo.lock, which it requires. */
async function wasmBindgen(): Promise<string> {
	const wanted = crate("wasm-bindgen").version;
	const own = join(target, "tools", `wasm-bindgen-${wanted}`);
	for (const bin of ["wasm-bindgen", join(own, "bin/wasm-bindgen")]) {
		const have = await $`${bin} --version`.quiet().nothrow();
		if (have.exitCode === 0 && have.text().trim().endsWith(` ${wanted}`)) return bin;
	}
	await $`cargo install wasm-bindgen-cli --version ${wanted} --locked --root ${own}`;
	return join(own, "bin/wasm-bindgen");
}

/** The characters a double-byte charset encodes, a row per lead byte. */
function charset(label: string, lastRow: number): string {
	const decoder = new TextDecoder(label);
	let text = "";
	for (let row = 0xa1; row <= lastRow; row++) {
		for (let cell = 0xa1; cell <= 0xfe; cell++) {
			const char = decoder.decode(new Uint8Array([row, cell]));
			if ([...char].length === 1 && char !== "\ufffd") text += char;
		}
	}
	return text;
}

/**
 * The fonts src/fonts.rs fetches. The CJK one is cut from 16 MB to the
 * characters of the Chinese, Japanese and Korean national charsets.
 */
async function fonts(to: string) {
	const cjk = await fetchPinned(
		"https://raw.githubusercontent.com/notofonts/noto-cjk/523d033d6cb47f4a80c58a35753646f5c3608a78/Sans/OTF/SimplifiedChinese/NotoSansCJKsc-Regular.otf",
		"2c76254f6fc379fddfce0a7e84fb5385bb135d3e399294f6eeb6680d0365b74b",
	);
	const arabic = await fetchPinned(
		"https://raw.githubusercontent.com/google/fonts/1179807583d55291a13604e30b6affd988d08bb4/ofl/notonaskharabic/NotoNaskhArabic%5Bwght%5D.ttf",
		"67b5a525a661b607971fbd3f96a81b89d3a768e74534fca84f18ac97e6fab72f",
	);
	const chars = charset("gb2312", 0xf7) + charset("euc-jp", 0xf4) + charset("euc-kr", 0xfe);
	const subset = await subsetFont(Buffer.from(await Bun.file(cjk).bytes()), chars, {
		targetFormat: "sfnt",
		// The renderer draws unhinted outlines, and HarfBuzz fails on this many
		// glyphs with their hints.
		noHinting: true,
	});
	await Bun.write(join(to, "cjk.otf"), subset);
	await cp(arabic, join(to, "arabic.ttf"));
	await cp(join(source, "web/fonts-license.txt"), join(to, "LICENSE.txt"));
}

async function web() {
	const triple = "wasm32-unknown-unknown";
	await $`rustup target add ${triple}`.quiet();
	await $`cargo rustc -p gallery --lib --crate-type cdylib --target ${triple} ${profileFlags}`;
	const bindgen = await wasmBindgen();
	await rm(out, { recursive: true, force: true });
	await $`${bindgen} --target web --no-typescript --out-dir ${join(out, "pkg")} ${join(target, triple, profile, "gallery.wasm")}`;
	await cp(join(source, "web/index.html"), join(out, "index.html"));
	await fonts(join(out, "fonts"));
	console.log(out);
	if (!run) return;
	const server = Bun.serve({
		port: Number(process.env.PORT ?? 8080),
		async fetch(request) {
			const { pathname } = new URL(request.url);
			const file = Bun.file(join(out, pathname === "/" ? "index.html" : pathname));
			return (await file.exists()) ? new Response(file) : new Response("Not found", { status: 404 });
		},
	});
	console.log(`${server.url}`);
}

async function ios() {
	const triple = "aarch64-apple-ios-sim";
	await $`rustup target add ${triple}`.quiet();
	await $`cargo build -p gallery --bin gallery --target ${triple} ${profileFlags}`.env({
		...process.env,
		IPHONEOS_DEPLOYMENT_TARGET: "16.0",
	});
	const app = join(out, "Gallery.app");
	await rm(app, { recursive: true, force: true });
	await mkdir(app, { recursive: true });
	await cp(join(target, triple, profile, "gallery"), join(app, "gallery"));
	await fill("ios/Info.plist", join(app, "Info.plist"));
	await $`codesign --force --sign - ${app}`.quiet();
	console.log(app);
	if (!run) return;
	type Device = { name: string; udid: string; state: string };
	const list: { devices: Record<string, Device[]> } =
		await $`xcrun simctl list devices available -j`.json();
	const phones = Object.values(list.devices).flat().filter(d => d.name.startsWith("iPhone"));
	const phone = phones.find(d => d.state === "Booted") ?? phones[0];
	if (!phone) throw new Error("no iPhone simulator: add one in Xcode");
	await $`xcrun simctl bootstatus ${phone.udid} -b`.quiet();
	await $`open -a Simulator`.nothrow();
	await $`xcrun simctl install ${phone.udid} ${app}`;
	await $`xcrun simctl launch --terminate-running-process ${phone.udid} ${id}`;
}

/** Downloads `url` once, checking it against its pinned checksum. */
async function fetchPinned(url: string, sha256: string): Promise<string> {
	const path = join(target, "gallery/deps", basename(url));
	const file = Bun.file(path);
	const bytes = (await file.exists()) ? await file.bytes() : await (await fetch(url)).bytes();
	const actual = new Bun.CryptoHasher("sha256").update(bytes).digest("hex");
	if (actual !== sha256) throw new Error(`${url} has SHA-256 ${actual}, not ${sha256}`);
	if (!(await file.exists())) await Bun.write(path, bytes);
	return path;
}

/** The newest version directory in `dir`. */
async function newest(dir: string): Promise<string> {
	const names = (await $`ls ${dir}`.text()).split("\n").filter(name => /\d/.test(name));
	const last = names.sort(new Intl.Collator("en", { numeric: true }).compare).at(-1);
	if (!last) throw new Error(`${dir} is empty: install it with sdkmanager`);
	return join(dir, last);
}

/** A Python with tomllib (3.11+), which the framework's resource script needs. */
async function python(): Promise<string> {
	for (const bin of ["python3", "python3.14", "python3.13", "python3.12", "python3.11"]) {
		if ((await $`${bin} -c ${"import tomllib"}`.quiet().nothrow()).exitCode === 0) return bin;
	}
	throw new Error("the Android build needs Python 3.11 or newer");
}

async function android() {
	const sdk = process.env.ANDROID_HOME;
	if (!sdk) throw new Error("ANDROID_HOME is not set");
	const triple = "aarch64-linux-android";
	const api = "28";
	const ndk = process.env.ANDROID_NDK_HOME ?? (await newest(join(sdk, "ndk")));
	const host = process.platform === "darwin" ? "darwin-x86_64" : "linux-x86_64";
	const llvm = join(ndk, "toolchains/llvm/prebuilt", host);
	const clang = join(llvm, "bin", `${triple}${api}-clang`);
	await $`rustup target add ${triple}`.quiet();
	await $`cargo rustc -p gallery --lib --crate-type cdylib --target ${triple} ${profileFlags} -- -C link-arg=-Wl,-z,max-page-size=16384`.env(
		{
			...process.env,
			CC_aarch64_linux_android: clang,
			CXX_aarch64_linux_android: `${clang}++`,
			AR_aarch64_linux_android: join(llvm, "bin/llvm-ar"),
			CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER: clang,
		},
	);

	const tools = await newest(join(sdk, "build-tools"));
	const jar = join(await newest(join(sdk, "platforms")), "android.jar");
	const work = join(out, "work");
	await rm(work, { recursive: true, force: true });
	const [res, gen, classes, apk] = ["res", "gen", "classes", "apk"].map(dir => join(work, dir)) as [
		string, string, string, string,
	];
	const lib = join(apk, "lib/arm64-v8a");
	for (const dir of [res, gen, classes, lib]) await mkdir(dir, { recursive: true });

	// The framework's activity, with the strings and tables it reads. Its
	// scripts and pins are those of tools/android/build.sh in the same checkout.
	const framework = join(dirname(crate("stencil-platform").manifest_path), "../..");
	const verifier = crate("rustls-platform-verifier-android").version;
	if (verifier !== "0.2.0") throw new Error(`pin the Java part of rustls-platform-verifier ${verifier}`);
	const aar = await fetchPinned(
		`https://raw.githubusercontent.com/rustls/rustls-platform-verifier/maven-archive/android-release-support/maven/org/rustls/rustls-platform-verifier/${verifier}/rustls-platform-verifier-${verifier}.aar`,
		"aa021794230fbc2f0be355999e2cf67398dd563de066a2e17001ffbd0b69101b",
	);
	const kotlin = await fetchPinned(
		"https://repo.maven.apache.org/maven2/org/jetbrains/kotlin/kotlin-stdlib/2.2.10/kotlin-stdlib-2.2.10.jar",
		"9c67cc79efd6b9215b49d2a4308f5f3433537376c7c88e89bdd6729bd096e61a",
	);
	const r8 = await fetchPinned(
		"https://dl.google.com/dl/android/maven2/com/android/tools/r8/8.10.21/r8-8.10.21.jar",
		"bbdf3f6431af895d72a5f4bed6fbdde2b43241ec98b36992c554ce4a6dd7892b",
	);
	await $`unzip -q ${aar} classes.jar ${"res/*"} -d ${work}`;
	await $`${await python()} ${join(framework, "tools/android/notification-resources.py")} ${res}`;
	await $`bash ${join(framework, "tools/android/file-media.sh")} ${gen}`
		.cwd(framework)
		.env({ ...process.env, CARGO_TARGET_DIR: join(target, "gallery/framework") });

	const manifest = join(work, "AndroidManifest.xml");
	await fill("android/AndroidManifest.xml", manifest);
	const [resources, unsigned, aligned] = ["res.zip", "unsigned.apk", "aligned.apk"].map(f => join(work, f)) as [
		string, string, string,
	];
	const aapt2 = join(tools, "aapt2");
	await $`${aapt2} compile --dir ${res} -o ${resources}`;
	const debuggable = release ? [] : ["--debug-mode"];
	await $`${aapt2} link -o ${unsigned} -I ${jar} --manifest ${manifest} --java ${gen} --custom-package so.stencil.platform ${debuggable} ${resources}`;

	const java = [
		...new Bun.Glob("**/*.java").scanSync({ cwd: join(framework, "lib/platform/src/android/java"), absolute: true }),
		...new Bun.Glob("**/*.java").scanSync({ cwd: gen, absolute: true }),
	];
	const boot = `${jar}:${join(tools, "core-lambda-stubs.jar")}`;
	await $`javac -nowarn -encoding UTF-8 -source 8 -target 8 -bootclasspath ${boot} -d ${classes} ${java}`.quiet();
	const activity = join(work, "platform.jar");
	await $`jar cf ${activity} -C ${classes} .`;
	await $`java -cp ${r8} com.android.tools.r8.D8 --release --min-api ${api} --lib ${jar} --output ${apk} ${activity} ${join(work, "classes.jar")} ${kotlin}`;

	const so = join(lib, "libgallery.so");
	await $`${join(llvm, "bin/llvm-strip")} --strip-all -o ${so} ${join(target, triple, profile, "libgallery.so")}`;
	if ((await $`${join(llvm, "bin/llvm-readelf")} -d ${so}`.text()).includes("libc++_shared.so")) {
		await cp(join(llvm, "sysroot/usr/lib", triple, "libc++_shared.so"), join(lib, "libc++_shared.so"));
	}
	await $`zip -q -r -0 ${unsigned} lib`.cwd(apk);
	await $`zip -q ${unsigned} classes.dex`.cwd(apk);

	const keystore = join(process.env.HOME ?? "", ".android/debug.keystore");
	if (!(await Bun.file(keystore).exists())) {
		await mkdir(dirname(keystore), { recursive: true });
		await $`keytool -genkeypair -keystore ${keystore} -storepass android -keypass android -alias androiddebugkey -keyalg RSA -keysize 2048 -validity 10000 -dname ${"CN=Android Debug,O=Android,C=US"}`;
	}
	const signed = join(out, "Gallery.apk");
	await $`${join(tools, "zipalign")} -f -P 16 4 ${unsigned} ${aligned}`;
	await $`${join(tools, "apksigner")} sign --ks ${keystore} --ks-pass pass:android --out ${signed} ${aligned}`;
	console.log(signed);
	if (!run) return;
	const adb = join(sdk, "platform-tools/adb");
	await $`${adb} install -r ${signed}`;
	await $`${adb} shell am start -S -n ${id}/so.stencil.platform.StencilActivity`;
}

const builds: Record<string, () => Promise<void>> = { web, ios, android };
const build = builds[platform ?? ""];
if (!build) throw new Error("usage: bun tools/gallery.ts <web|ios|android> [--run] [--release]");
await build();
