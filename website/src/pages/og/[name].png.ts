// Link previews: the logo over a screenshot, for the site and each component.
import { existsSync } from "node:fs";
import type { APIRoute, GetStaticPaths } from "astro";
import sharp from "sharp";
import logo from "../../../../assets/logo/logo.svg?raw";
import { components } from "../../lib/gallery";

export const getStaticPaths = (() => [
	{ params: { name: "brayer" }, props: { shot: "stocks" } },
	...components.map(({ id }) => ({ params: { name: id }, props: { shot: id } })),
]) satisfies GetStaticPaths;

const [width, height] = [1200, 630];
const shotWidth = 1040;
const shotTop = 150;
const shotHeight = height - shotTop;

export const GET: APIRoute = async ({ props }) => {
	const used = `src/assets/shots/${props.shot}-used-light.webp`;
	const shot = await sharp(existsSync(used) ? used : `src/assets/shots/${props.shot}-light.webp`)
		.resize({ width: shotWidth })
		.extract({ left: 0, top: 0, width: shotWidth, height: shotHeight })
		.composite([
			{
				// Rounds the upper corners; the lower edge runs off the picture.
				input: Buffer.from(
					`<svg width="${shotWidth}" height="${shotHeight}"><rect width="${shotWidth}" height="${height}" rx="14"/></svg>`,
				),
				blend: "dest-in",
			},
		])
		.png()
		.toBuffer();
	const frame = `<svg xmlns="http://www.w3.org/2000/svg" width="${width}" height="${height}">
		<rect width="100%" height="100%" fill="#e9eefc"/>
		<rect x="78" y="${shotTop - 2}" width="${shotWidth + 4}" height="${height}" rx="16" fill="#c9d3ee"/>
	</svg>`;
	const png = await sharp(Buffer.from(frame))
		.composite([
			{ input: await sharp(Buffer.from(logo), { density: 144 }).resize({ height: 64 }).toBuffer(), left: 80, top: 46 },
			{ input: shot, left: 80, top: shotTop },
		])
		.png({ palette: true, quality: 90 })
		.toBuffer();
	return new Response(new Uint8Array(png), { headers: { "Content-Type": "image/png" } });
};
