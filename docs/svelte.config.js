import adapter from '@sveltejs/adapter-static';
import { vitePreprocess } from '@sveltejs/vite-plugin-svelte';
import { mdsvex } from 'mdsvex';

/** @type {import('@sveltejs/kit').Config} */
const config = {
	extensions: ['.svelte', '.md', '.svx'],
	preprocess: [
		vitePreprocess({}),
		mdsvex({
			extensions: ['.md', '.svx']
		})
	],

	kit: {
		adapter: adapter({
			pages: 'build',
			assets: 'build',
			fallback: '404.html',
			precompress: false,
			strict: true
		}),
		paths: {
			base: '',  // Empty for custom domain (boxmux.com)
			assets: '' // Assets served from root
		},
		prerender: {
			// Every page without parameters, and each doc page the docs route lists. A page that
			// fails to build fails the build, rather than leaving the site without it.
			entries: ['*'],
			handleHttpError: 'fail'
		}
	}
};

export default config;