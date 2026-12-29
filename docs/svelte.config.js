import { readFileSync } from 'node:fs';
import adapter from '@sveltejs/adapter-static';
import { vitePreprocess } from '@sveltejs/vite-plugin-svelte';
import { mdsvex } from 'mdsvex';
import { headingIds, highlighted, pageLinks, scrollingTables } from './markdown.js';

// The two sites built from this folder, each with its routes in src/sites/<site>, its files in
// static/<site>, and its output in build/<site>.
const sites = {
	home: { base: '' }, // https://boxmux.com
	docs: { base: '/boxmux' } // https://docs.bahramj.com/boxmux/
};
const site = process.env.SITE ?? '';
if (!(site in sites)) {
	throw new Error(`SITE is "${site}": name the site to build, ${Object.keys(sites).join(' or ')}`);
}
const { base } = sites[/** @type {keyof typeof sites} */ (site)];
const other = site === 'home' ? 'docs' : 'home';

/** @type {import('@sveltejs/kit').Config} */
const config = {
	extensions: ['.svelte', '.md'],
	preprocess: [
		vitePreprocess({}),
		mdsvex({
			extensions: ['.md'],
			highlight: { highlighter: highlighted },
			rehypePlugins: [headingIds, scrollingTables, [pageLinks, { base }]]
		})
	],

	kit: {
		adapter: adapter({
			pages: `build/${site}`,
			assets: `build/${site}`,
			fallback: '404.html',
			precompress: false,
			strict: true
		}),
		files: { routes: `src/sites/${site}`, assets: `static/${site}` },
		// Links are whole paths, the same in the built page and in the browser.
		paths: { base, relative: false },
		// One commit builds the same pages every time: the build is named by the version, not the hour.
		version: { name: readFileSync('../version.txt', 'utf8').trim() },
		// The other site's routes have no generated types in this build.
		typescript: {
			config: (config) => {
				config.exclude = [...(config.exclude ?? []), `../src/sites/${other}/**`];
				return config;
			}
		},
		prerender: {
			// Every page without parameters, and each page the docs route lists. A page that fails to
			// build, or a link to a page or a heading that is not there, fails the build.
			entries: ['*'],
			handleHttpError: 'fail',
			handleMissingId: 'fail'
		}
	}
};

export default config;
