// Every page is built once, when the site is built, into a folder of its own holding its
// index.html (and the data its links load). A page loaded directly, or linked from elsewhere, is
// that page: the host answers /docs/api by sending the browser on to /docs/api/, where it is.
export const prerender = true;
export const trailingSlash = 'always';
