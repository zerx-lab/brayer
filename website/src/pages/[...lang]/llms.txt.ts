import type { APIRoute } from "astro";
import { localeRoutes } from "../../i18n";
import { index } from "../../lib/markdown";

export const getStaticPaths = localeRoutes;

export const GET: APIRoute = async ({ props }) => new Response(await index(props.locale));
