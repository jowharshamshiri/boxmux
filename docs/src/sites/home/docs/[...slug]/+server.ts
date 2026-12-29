// The addresses the documentation's pages have on this site, https://boxmux.com/docs/<page>/. Each
// leads to the page at its place in the documentation, and keeps the #heading. The host serves
// files alone and answers with no redirect, so each is a small page whose script goes first: the
// refresh would drop the heading.
import type { EntryGenerator, RequestHandler } from './$types.js';
import { docsUrl } from '$lib/config';
import { slugs } from '$lib/utils';

export const prerender = true;
export const trailingSlash = 'always';
export const entries: EntryGenerator = () => slugs().map((slug) => ({ slug }));

export const GET: RequestHandler = ({ params }) => {
	const slug = params.slug.replace(/\/$/, '');
	const address = slug === '' ? docsUrl : `${docsUrl}${slug}/`;
	return new Response(
		`<!DOCTYPE html>
<html lang="en">
  <head>
    <meta charset="utf-8">
    <title>This page has moved</title>
    <link rel="canonical" href="${address}">
    <script>location.replace("${address}" + location.search + location.hash);</script>
    <meta http-equiv="refresh" content="0; url=${address}">
  </head>
  <body>
    <p>This page is at <a href="${address}">${address}</a>.</p>
  </body>
</html>
`,
		{ headers: { 'content-type': 'text/html' } }
	);
};
