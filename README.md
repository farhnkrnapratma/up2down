<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/logo/up2down-wordmark-lockup-dark.svg">
    <img src="assets/logo/up2down-wordmark-lockup.svg" alt="up2down" width="534">
  </picture>
</p>

# up2down

up2down converts HTML to clean GitHub Flavored Markdown, for anyone who turns web pages into text for large language models. It runs in Node.js, Bun, browsers, Cloudflare Workers and Rust.

[![CircleCI](https://dl.circleci.com/status-badge/img/circleci/stZqvYiNAK17m5zy7ERCb/5KDDkHQnUroSHKP957pxaW/tree/main.svg?style=svg)](https://dl.circleci.com/status-badge/redirect/circleci/stZqvYiNAK17m5zy7ERCb/5KDDkHQnUroSHKP957pxaW/tree/main) [![npm](https://img.shields.io/npm/v/@up2down/up2down?label=npm)](https://www.npmjs.com/package/@up2down/up2down) [![crates.io](https://img.shields.io/crates/v/up2down?label=crates.io)](https://crates.io/crates/up2down) ![License](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue)

> **Alpha.** The API may change from one release to the next.

## Example

```js
import { convert } from "@up2down/up2down";

const html = `
  <nav><a href="/">Home</a> | <a href="/blog/">Blog</a></nav>
  <h1>Release notes</h1>
  <p>Version 2 adds <strong>tables</strong>. Read the <a href="/docs/tables">guide</a>.</p>
  <p class="ad">Buy the pro plan!</p>`;

console.log(convert(html, { baseUrl: "https://example.com/", excludeSelectors: [".ad"] }));
```

Output:

```md
# Release notes

Version 2 adds **tables**. Read the [guide](https://example.com/docs/tables).
```

The `<nav>` is dropped without being asked, `.ad` is dropped by the selector, and relative links are resolved against `baseUrl`.

## Quick start

```sh
npm install @up2down/up2down@0.1.0-alpha.20270102.2
node -e 'const { convert } = require("@up2down/up2down"); console.log(convert("<h1>Hello</h1>"))'
```

Output:

```md
# Hello
```

For Rust, run `cargo add up2down@0.1.0-alpha.20270102.2`. [Installation](docs/01-getting-started/01-installation.md) covers Bun, browsers and supported platforms.

## Features

- **Readable output.** Headings, lists, task lists, tables, code blocks, links and images become GitHub Flavored Markdown, with punctuation escaped only where it would change the meaning.
- **Less noise for LLMs.** Scripts, styles, navigation, SVG and other non-text elements are dropped by default.
- **Keep only what you want.** CSS selectors drop page chrome, or bring back anything dropped by default.
- **Links that work anywhere.** Relative URLs are resolved against the page's address.
- **Safe on hostile pages.** `javascript:` and `data:` links are removed, text cannot become HTML, and deep nesting cannot exhaust the stack. The escaping is proven in Lean.
- **One converter everywhere.** A native addon for Node.js and Bun, WebAssembly for browsers and Workers, and a Rust crate, all with the same output.

## Documentation

The documentation and a browser playground are online at [up2down.fkp.my.id](https://up2down.fkp.my.id); the site's source is in [`website/`](website).

[The documentation](docs/README.md) has a tutorial, task guides, a full reference and explanations:

- [Getting started](docs/01-getting-started/01-installation.md): install and convert your first page, in JavaScript or Rust.
- [Guides](docs/02-guides/01-convert-a-web-page-for-an-llm.md): prepare pages for LLMs, choose selectors, run in browsers and Workers, handle untrusted HTML.
- [Reference](docs/03-reference/01-javascript-api.md): the JavaScript and Rust APIs, every option, every HTML element, errors and limits.
- [Explanation](docs/04-explanation/01-how-conversion-works.md): how conversion and escaping work, and known limitations.

## Contributing, security and license

- Contributing: [`CONTRIBUTING.md`](CONTRIBUTING.md) explains how to build, test and submit changes.
- Code of conduct: everyone taking part in this project follows the [Code of Conduct](CODE_OF_CONDUCT.md).
- Security: report vulnerabilities as described in [`SECURITY.md`](SECURITY.md).
- License: [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option.
