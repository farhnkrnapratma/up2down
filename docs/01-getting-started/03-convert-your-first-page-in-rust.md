# Convert your first page in Rust

In this tutorial you create a Rust program that converts HTML to Markdown, first with the defaults and then with options.

## Prerequisites

- Rust 1.85 or newer, with Cargo.

## 1. Create a project

```sh
cargo new up2down-demo
cd up2down-demo
cargo add up2down@0.1.0-alpha.20270104.1
```

## 2. Write the program

Replace `src/main.rs` with:

```rust
use up2down::{ConversionOptions, HeadingStyle};

fn main() -> Result<(), String> {
    let markdown = up2down::convert("<h1>Hello</h1><p>From <em>Rust</em>.</p>");
    println!("{markdown}");
    println!("---");

    let options = ConversionOptions::new()
        .heading_style(HeadingStyle::Setext)
        .exclude_selectors(vec!["footer".to_string()]);
    let markdown = up2down::convert_with_options("<h1>Hello</h1><footer>(c)</footer>", &options)?;
    println!("{markdown}");
    Ok(())
}
```

- `up2down::convert` uses the default options. It cannot fail, so it returns a `String`.
- `ConversionOptions::new()` starts from the defaults; each builder method sets one option.
- `convert_with_options` returns `Result<String, String>`, because a selector can be invalid. `?` passes that error on.

## 3. Run it

```sh
cargo run
```

Output:

```md
# Hello

From *Rust*.
---
Hello
=====
```

The second conversion uses setext headings (`Hello` underlined with `=`) and drops the `<footer>`.

## Next steps

- [Use the Rust crate](../02-guides/06-use-the-rust-crate.md): every option, struct syntax and threads.
- [Rust API](../03-reference/04-rust-api.md).

---

← [Convert your first page](02-convert-your-first-page.md) · [Index](../README.md) · [Convert a web page for an LLM](../02-guides/01-convert-a-web-page-for-an-llm.md) →
