# From Zero to Hero: Rust and Laravel for Rust

## How this book works

This book takes you from your first line of Rust to shipping a real, tested web API with Laravel for Rust. It is written for someone who may never have programmed before, and it grows in difficulty chapter by chapter.

The book has two parts:

- **Part I: Rust** (chapters 1 to 10). The language itself: variables, ownership, types, errors, traits, iterators, concurrency and async. Nothing here depends on a web framework.
- **Part II: Laravel for Rust** (chapters 11 to 19). A full-stack framework built on Axum and Tokio. It gives you routing, validation, an ORM, migrations, queues, testing and an OpenAPI generator, in the style of PHP Laravel but with Rust's types.

Each chapter follows the same shape:

1. **You will learn**: a short list of goals.
2. **The explanation**: plain English first, then the code.
3. **Try it**: a small exercise you do on your own computer.
4. **Checkpoint**: three questions. If you can answer them, move on.

## Command colours

Every command in this book is coloured the same way, so you can tell at a glance what it does:

{{legend}}

The command name (`cargo`, `rustc`, `rustup`, `laravel`) is always teal. The action word after it has its own colour: creating is green, deleting is red, running is blue, testing is purple, building is amber.

## What you need

- A computer with a terminal (macOS, Linux or Windows).
- About 4 GB of free disk space for Rust and the tools.
- Patience. Rust asks you to be precise, and the compiler's messages are your teacher. Read them.

No prior Rust or Laravel knowledge is assumed. Some programming experience helps, but it is not required.

## How the code is checked

Every complete Rust program in Part I is compiled automatically when this book is built. Code blocks are labelled:

| Label (text after the opening three backticks) | Meaning |
| --- | --- |
| `rust` | A complete program. It must compile and run. |
| `rust,fails` | An intentional mistake. It must fail to compile, and the chapter explains why. |
| `rust,snippet` | A fragment. Shown for reading, not compiled on its own. |
| `rust,laravel` | Laravel for Rust code, taken from the framework's documentation or the example project. Read it against the source in the project. |

Part II is about a framework that needs its own project to run. Its `rust,laravel` blocks are reference code taken from the framework's documentation and from this project. They are not compiled by this book's checker. The project's own gate, `scripts/check.sh`, tests the real code, so use it to confirm your work.

## The one rule

**Type the code yourself.** Copying is fast, but the compiler errors you cause by typing are how you learn. Break the code on purpose, read the error, and fix it.

## Roadmap

| Part | Chapters | Outcome |
| --- | --- | --- |
| I. Rust | 1 to 10 | You can write, test and organise a Rust program that handles errors and runs concurrent work. |
| II. Laravel for Rust | 11 to 19 | You can build, test and document an API resource, then prepare it for production. |
| Appendix | A | A cheat sheet and glossary to keep. |

Let's begin with the tools.
