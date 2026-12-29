# BoxMux's sites

The source of [boxmux.com](https://boxmux.com), the home page, and of the documentation at
[docs.bahramj.com/boxmux](https://docs.bahramj.com/boxmux/): two static SvelteKit sites that share
their components, styled with Tailwind CSS. The documentation's pages are written in Markdown.

## Layout

```
docs/
├── src/
│   ├── content/        the documentation pages, one Markdown file per page
│   ├── lib/
│   │   ├── config.ts   site title, quick links, home page features
│   │   └── components/ layout, navigation and UI components
│   └── sites/
│       ├── home/       boxmux.com: the home page, and /docs/<page>/, which leads to the documentation
│       └── docs/       the documentation
├── static/home/        boxmux.com's images, logos and CNAME
├── markdown.js         what a page's Markdown becomes: heading ids, colored code, links
└── svelte.config.js    the two sites; SITE=home or SITE=docs says which is built
```

Each file in `src/content/` becomes a page at `/boxmux/<file name>/` (for example
`src/content/plugin-system.md` is `/boxmux/plugin-system/`). A file in a subdirectory with an
`index.md` is served at the directory's name.

## Writing a page

Every page starts with frontmatter; pages without it are not served:

```markdown
---
title: Plugin System
description: One sentence describing the page.
---

## First section

...
```

Link to another page by its Markdown file, from the file the link is in:
`[Themes](styling/theme.md)`. Such a link works on GitHub too, and one that names no page fails the
build. A link to a heading names its id, which is the heading's text in lower case with a `-` for
each run of other characters: `api.md#replace-box-content`. A page keeps its name and a heading its
text where it can, since released programs and other sites link them.

Describe only what the code in this repository does, and make every complete YAML example one that
BoxMux loads.

## Commands

You need Node.js 20 or newer.

```bash
cd docs
npm ci                # install the dependencies from package-lock.json
npm run dev:docs      # local preview of the documentation with live reload
npm run build         # type-check, then build both sites into docs/build/docs and docs/build/home
npm run preview:docs  # serve the built documentation
npm run check         # type-check the Svelte and TypeScript code
```

`dev`, `build`, `preview` and `check` each take `:home` or `:docs`.

## Publishing

The documentation is published at docs.bahramj.com with each release of BoxMux, from the commit
released. boxmux.com is published by `scripts/deploy-site.sh` (from the repository root), which
builds it and publishes `docs/build/home` to the `gh-pages` branch. `scripts/deploy-site.sh
--dry-run` builds and commits to a local `gh-pages` worktree without pushing. The script refuses
to run while `docs/` has uncommitted changes.
