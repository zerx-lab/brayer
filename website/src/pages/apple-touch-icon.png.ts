import type { APIRoute } from "astro";
import sharp from "sharp";
import icon from "../../../assets/logo/app-icon.svg?raw";

/** The app icon without its margin: iOS rounds the corners itself. */
export const GET: APIRoute = async () => {
	const png = await sharp(Buffer.from(icon.replace('viewBox="0 0 1024 1024"', 'viewBox="154 154 716 716"')))
		.resize(180, 180)
		.png()
		.toBuffer();
	return new Response(new Uint8Array(png), { headers: { "Content-Type": "image/png" } });
};
