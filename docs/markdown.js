// What the documentation's Markdown becomes when a site is built: headings with ids, code in
// colour, tables that scroll, and links between pages. The built page holds all of it, with no script to draw it.
import { existsSync } from 'node:fs';
import path from 'node:path';
import { escapeSvelte } from 'mdsvex';
import { createHighlighter } from 'shiki';

const content = path.resolve('src/content');

const highlighter = await createHighlighter({
	themes: ['github-light', 'github-dark'],
	langs: ['bash', 'c', 'json', 'python', 'sh', 'yaml']
});

/**
 * A code block in colour, for the light theme and the dark one. A block with no language is text.
 * @param {string} code
 * @param {string | null | undefined} lang
 */
export function highlighted(code, lang) {
	const html = highlighter.codeToHtml(code, {
		lang: lang || 'text',
		themes: { light: 'github-light', dark: 'github-dark' },
		defaultColor: false,
		transformers: [
			{
				pre(node) {
					this.addClassToHast(node, 'shiki-wrapper not-prose');
				}
			}
		]
	});
	return `{@html \`${escapeSvelte(html)}\`}`;
}

/** @typedef {{ type: string, tagName?: string, value?: string, properties?: Record<string, any>, children?: Node[] }} Node */

/** @type {(node: Node, see: (node: Node) => void) => void} */
function walk(node, see) {
	see(node);
	for (const child of node.children ?? []) walk(child, see);
}

/** @type {(node: Node) => string} */
function textOf(node) {
	if (node.children) return node.children.map(textOf).join('');
	return (node.value ?? '')
		.replace(/<[^>]*>/g, '')
		.replace(/&#(\d+);/g, (_, code) => String.fromCodePoint(Number(code)))
		.replace(/&lt;/g, '<')
		.replace(/&gt;/g, '>')
		.replace(/&quot;/g, '"')
		.replace(/&amp;/g, '&');
}

/** Gives each heading of a page an id made of its text; one that repeats is numbered from its second. */
export function headingIds() {
	return (/** @type {Node} */ tree) => {
		/** @type {Map<string, number>} */
		const taken = new Map();
		walk(tree, (node) => {
			if (!/^h[1-6]$/.test(node.tagName ?? '')) return;
			const id = textOf(node)
				.toLowerCase()
				.replace(/[^a-z0-9]+/g, '-');
			const before = taken.get(id) ?? 0;
			taken.set(id, before + 1);
			node.properties = { ...node.properties, id: before === 0 ? id : `${id}-${before}` };
		});
	};
}

/** Puts each table in a box of its own, which scrolls when the table is wider than the page's text. */
export function scrollingTables() {
	return (/** @type {Node} */ tree) => {
		walk(tree, (node) => {
			if (!node.children || node.properties?.className?.includes('table-scroll')) return;
			node.children = node.children.map((child) =>
				child.tagName === 'table'
					? {
							type: 'element',
							tagName: 'div',
							properties: { className: ['table-scroll'] },
							children: [child]
						}
					: child
			);
		});
	};
}

/**
 * Leads a link to another page's Markdown file, as `[Themes](styling/theme.md#colors)`, to that
 * page. A link that names no page of the documentation fails the build.
 * @param {{ base: string }} options
 */
export function pageLinks({ base }) {
	return (/** @type {Node} */ tree, /** @type {{ filename: string }} */ file) => {
		walk(tree, (node) => {
			const href = node.tagName === 'a' ? node.properties?.href : undefined;
			if (typeof href !== 'string' || href.startsWith('#') || /^[a-z]+:/.test(href)) return;
			const [name, heading] = href.split('#');
			const page = path.resolve(path.dirname(file.filename), name);
			const slug = path.relative(content, page);
			if (!name.endsWith('.md') || slug.startsWith('..') || !existsSync(page)) {
				throw new Error(
					`${file.filename} links ${href}: name the page's Markdown file, from this one`
				);
			}
			const at = slug.replace(/\.md$/, '').replace(/(^|\/)index$/, '');
			node.properties = {
				...node.properties,
				href: `${base}/${at === '' ? '' : `${at}/`}${heading ? `#${heading}` : ''}`
			};
		});
	};
}
