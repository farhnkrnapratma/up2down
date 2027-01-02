# Use the WebAssembly build in Node.js

Use the WebAssembly build instead of the native addon in Node.js. Use this on a platform without a prebuilt addon, or to test browser code in Node.js.

## Prerequisites

- up2down installed ([Installation](../01-getting-started/01-installation.md)).
- Node.js 20.6 or newer, for `import.meta.resolve`.

## Steps

1. **Read the module and load it.** Node.js has no URL to fetch the module from, so read the file and pass the bytes to `load`. `@up2down/up2down/wasm` resolves to the file inside the package:

   ```js
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { convert, load } from "@up2down/up2down/lazy";

const wasmPath = fileURLToPath(import.meta.resolve("@up2down/up2down/wasm"));
await load(readFileSync(wasmPath));
console.log(convert("<h1>Hello from WebAssembly</h1>"));
```

2. **Run it:**

   ```sh
   node wasm-node.mjs
   ```

   Output:

```md
# Hello from WebAssembly
```

After `load` resolves, both `convert` and `convertAsync` from `/lazy` work, and later `load` calls return the same promise:

```js
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { convertAsync } from "@up2down/up2down/lazy";
import { load } from "@up2down/up2down/lazy";

// In a browser, convertAsync loads the module by itself; Node.js has no URL to fetch it from.
await load(readFileSync(fileURLToPath(import.meta.resolve("@up2down/up2down/wasm"))));
console.log(await convertAsync("<p>Loaded <em>once</em>, reused after.</p>"));
```

Output:

```md
Loaded *once*, reused after.
```

## Troubleshooting

Calling `convert` from `/lazy` before `load` resolves throws:

```js
import { convert } from "@up2down/up2down/lazy";

try {
  convert("<h1>Too early</h1>");
} catch (error) {
  console.log(error.message);
}
```

Output:

```text
Cannot read properties of undefined (reading '__wbindgen_free')
```

`await load(...)` first, or use `convertAsync`.

## See also

- [Use up2down in a browser](03-use-up2down-in-a-browser.md)

---

← [Use up2down in Cloudflare Workers](04-use-up2down-in-cloudflare-workers.md) · [Index](../README.md) · [Use the Rust crate](06-use-the-rust-crate.md) →
