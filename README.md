This is a zero-dep static site generator and an experiment. I'm testing whether I can sustainably maintain a vibe-coded project in a programming language I'm not fluent in.

My original goal was to simulate what happens when someone with no software engineering background attempts to vibe-code an entire application, but I quickly learned that with absolutely no interventions, the project would just drive itself into the ground too quickly.

To avoid that, I'm now aiming for the minimum amount of intervention that still keeps the project stable. I only review for:
- functions grouped by clear responsibility
- near-100% test coverage with meaningful tests
- making sure the agents don't disable or weaken Clippy rules or tests

I intentionally overlook performance optimizations (like time complexity or borrowing instead of moving) and whether the code follows best-practice idioms of the language. I want to allow the system to degrade, but only in ways that are observable and fixable without rewriting it.

The zero-dependency constraint is also intentional. It prevents the project from being "done" too quickly and forces new features to be implemented incrementally instead of pulled in via libraries. Vibe-coded projects rarely fail at v1, they collapse later, when features are added and modifications accumulate.

It powers my real websites:
- [polgarand.org](https://polgarand.org)
- [polgarhivatal.nl](https://polgarhivatal.nl)
- [8f4e.com](https://8f4e.com)

## Features

- Partial TypeScript support: `.ts` assets are stripped of types and minified to `.js` (interfaces, simple generics, casts, and type annotations removed).
- Partial SCSS support: local `@use`/`@import` are inlined and simple nesting flattened; variables and mixins are not supported.
- Generates `.json` files alongside `.html` pages (content/title/css) to enable client-side routing.
- Minifies HTML, JS, and CSS.
- Parses `.json` files under `sites/<site>/data/` and exposes them to templates via `data.*` variables (e.g., `data.navigation.0.name`).
- Partial Liquid support: `include`, `assign` (with `where` filter), `for` (with `limit`, `forloop` vars like `first`, `last`, `index`, `index0`, `length`), `if`, `unless`, and basic `{{ variable }}` replacement.

## Workspace Architecture

<pre>
my-static-websites/
├── <a href="./Cargo.toml">Cargo.toml</a> (Cargo workspace and my-static-websites CLI package)
├── <a href="./crates">crates/</a> (Independent processing and development crates)
│   ├── <a href="./crates/css-minifier">css-minifier/</a> (CSS minification)
│   ├── <a href="./crates/dev-server">dev-server/</a> (Local development server)
│   ├── <a href="./crates/front-matter">front-matter/</a> (Front matter and content parsing)
│   ├── <a href="./crates/html-minifier">html-minifier/</a> (Rendered HTML minification)
│   ├── <a href="./crates/js-minifier">js-minifier/</a> (JavaScript minification)
│   ├── <a href="./crates/json-parser">json-parser/</a> (JSON parsing for site data)
│   ├── <a href="./crates/liquid">liquid/</a> (Liquid rendering and variable dependency tracking)
│   ├── <a href="./crates/markdown">markdown/</a> (Markdown to HTML conversion)
│   ├── <a href="./crates/pipeline">pipeline/</a> (Runs asset and page transformers)
│   │   └── <a href="./crates/pipeline/Cargo.toml">Cargo.toml</a> (Transformer registry and execution order)
│   ├── <a href="./crates/scss">scss/</a> (SCSS imports and nesting)
│   └── <a href="./crates/typescript">typescript/</a> (TypeScript to JavaScript conversion)
├── <a href="./src">src/</a> (Generator and development tools)
│   ├── <a href="./src/main.rs">main.rs</a> (CLI entry point)
│   ├── <a href="./src/generate.rs">generate.rs</a> (Site build orchestration)
│   ├── <a href="./src/cache.rs">cache.rs</a> (Persistent build cache)
│   ├── <a href="./src/render_page.rs">render_page.rs</a> (Page rendering and routing JSON)
│   ├── <a href="./src/template_processors">template_processors/</a> (Page template composition and render cache)
│   ├── <a href="./src/watch.rs">watch.rs</a> (Rebuilds when site files change)
│   └── <a href="./src/snapshots">snapshots/</a> (Expected output for regression tests)
├── <a href="./sites">sites/</a> (Site content, templates, and assets)
│   ├── <a href="./sites/8f4e.com">8f4e.com/</a>
│   ├── <a href="./sites/polgarand.org">polgarand.org/</a>
│   ├── <a href="./sites/polgarhivatal.nl">polgarhivatal.nl/</a>
│   └── <a href="./sites/test">test/</a> (Generator test site)
├── <a href="./docs">docs/</a> (Repository and template documentation)
├── <a href="./hooks">hooks/</a> (Git hooks)
├── <a href="./skills">skills/</a> (Site maintenance workflows)
└── <a href="./.github/workflows">.github/workflows/</a> (CI and site deployment)
</pre>

## Requirements

To run the website locally, make sure you have the following installed:
- Git
- Rust

## Usage

To get the website running on your local machine, follow these steps:

### Clone the repository
```bash
git clone https://github.com/hngrhorace/my-static-websites.git
cd my-static-websites
```

### Quick Setup (Recommended)
```bash
make setup
```
This will install git hooks, build the project, and set up everything you need for development.

### Generate a site
```bash
cargo run generate <site_name>
```

This will generate the static files for the specified site. The site content should be located in `./sites/<site_name>/`.

Example:
```bash
cargo run generate polgarand.org
```

### Development with auto-regeneration
```bash
# Basic watch mode
cargo run watch <site_name>

# Watch mode with RAM-based output (Linux only)
cargo run watch <site_name> --ramdisk
```

This starts watching your site's directory for changes and automatically regenerates the site when files are modified. 

The `--ramdisk` flag enables storing generated files in RAM instead of on disk, which can help prevent SSD wear during development. This feature is only available on Linux systems and will automatically fall back to regular disk storage on other operating systems.

Both `generate` and `watch` reuse cached asset transformations and Liquid renders. Cache records live in `out/.static-site-cache/` alongside the generated site directories. You can remove this directory to clear the cache.

### Exclude archived content

Add a `.siteignore` file at the root of a site to skip archived content during page and post discovery and in watch mode. List one literal site-relative file or directory per line. A directory entry covers everything inside it. Blank lines and lines starting with `#` are ignored.

```text
_archived/
pages/old-projects/
posts/draft.md
```

Polgarand uses this to skip its `_archived/` directory in watch mode. To remove an already generated route from an existing output directory, regenerate into a clean output directory.

### Start development server
```bash
cargo run serve <site_name>
```

This starts a local development server to preview your generated site.

Environment overrides use the `STATIC_SITE_` prefix. For example, `STATIC_SITE_OUTPUT_DIR` sets the output directory and `STATIC_SITE_SERVER_PORT` sets the development server port.

### Deploy to Cloudflare Pages

In GitHub Actions, open **Deploy to Cloudflare Pages**, click **Run workflow**, and select `main`. Choose `polgarand.org`, `polgarhivatal.nl`, or both. The workflow builds and verifies the selected sites before deploying them.

## Site Structure

Each site should be organized in the following structure under `./sites/<site_name>/`:

```text
sites/<site_name>/
├── config.md    # Site configuration
├── assets/      # Stylesheets, scripts, and other assets
├── data/        # JSON data exposed to templates
├── includes/    # Liquid partials
├── layouts/     # Page layout templates
├── pages/       # Markdown, HTML, and Liquid pages
└── posts/       # Blog posts
```

The generated output will be placed in the `./out/` directory.
