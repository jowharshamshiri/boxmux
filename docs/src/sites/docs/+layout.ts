import { docsNavigation } from '$lib/components/doc-navigation.svelte';
import { docsSearch } from '$lib/components/doc-search.svelte';

// Every page is built once, into a folder of its own holding its index.html, so a page loaded
// directly, or linked from elsewhere, is that page.
export const prerender = true;
export const trailingSlash = 'always';

export async function load() {
	await docsNavigation.generateNavigation();
	await docsSearch.initializeSearchIndex();
	return {};
}
