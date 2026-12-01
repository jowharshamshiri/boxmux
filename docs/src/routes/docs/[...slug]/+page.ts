import { error } from '@sveltejs/kit';
import type { EntryGenerator, PageLoad } from './$types.js';
import type { DocFile } from '$lib/types/docs.js';
import { getDoc, slugFromPath } from '$lib/utils.js';

export const load: PageLoad = async (event) => {
    // Pages end in a slash (trailingSlash 'always'), which the rest parameter takes along.
    const doc: DocFile = await getDoc(event.params.slug.replace(/\/$/, ''));
    if (!doc || !doc.metadata) {
        error(404);
    }
    return {
        doc: doc.default,
        metadata: doc.metadata,
    };
};

// Every page of the content, so each is built into a file of its own: a folder's index.md is
// the folder's page, and the top one is /docs.
export const entries: EntryGenerator = () =>
    Object.keys(import.meta.glob('/src/content/**/*.md'))
        .map((path) => slugFromPath(path).replace(/(^|\/)index$/, ''))
        .filter((slug) => slug !== '')
        .map((slug) => ({ slug }));
