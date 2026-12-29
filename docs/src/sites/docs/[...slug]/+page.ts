import { error } from '@sveltejs/kit';
import type { EntryGenerator, PageLoad } from './$types.js';
import type { DocFile } from '$lib/types/docs.js';
import { getDoc, slugs } from '$lib/utils.js';

export const load: PageLoad = async (event) => {
	// Pages end in a slash (trailingSlash 'always'), which the rest parameter takes along.
	const doc: DocFile = await getDoc(event.params.slug.replace(/\/$/, ''));
	if (!doc || !doc.metadata) {
		error(404);
	}
	return {
		doc: doc.default,
		metadata: doc.metadata
	};
};

// Every page of the content but the first, which is the site's own first page.
export const entries: EntryGenerator = () =>
	slugs()
		.filter((slug) => slug !== '')
		.map((slug) => ({ slug }));
