import { newestRelease } from '$lib/release';

// The newest release, read from the manifest when the site is built. A server load, since only
// the build reads it: the manifest's host serves it to no browser of another site.
export async function load({ fetch }) {
	return { release: await newestRelease(fetch) };
}
