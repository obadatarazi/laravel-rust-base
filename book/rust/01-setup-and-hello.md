# Chapter 1: Setup and Hello, World

## You will learn

- How to install Rust with `rustup`.
- How Cargo, Rust's build tool and package manager, creates and runs projects.
- The anatomy of a Rust program: `fn main`, `println!`, and comments.

## Installing Rust

Rust is installed with **rustup**, its official installer. On macOS or Linux, open a terminal and run the command from [rustup.rs](https://rustup.rs). On Windows, download the installer from the same site.

Check that it worked:

```bash
rustc --version
cargo --version
```

- `rustc` is the **compiler**. It turns your source code into a program.
- `cargo` is the **build tool**. It creates projects, downloads libraries (called *crates*), compiles, runs tests and more. You will use Cargo almost every day.

To update Rust later, run `rustup update`.

## Your first project

```bash
cargo new hello
cd hello
cargo run
```

Cargo creates a folder called `hello` with this layout:

```text
hello/
├── Cargo.toml     project settings and dependencies
└── src/
    └── main.rs    your code
```

`cargo run` compiles the project and runs it. You should see `Hello, world!`.

## Anatomy of a program

Open `src/main.rs`:

```rust
fn main() {
    println!("Hello, world!");
}
```

Let's read it line by line:

- `fn` declares a **function**. Every Rust program starts running at the function called `main`.
- `main` is the name of the function. The empty parentheses `()` mean it takes no inputs.
- `{ ... }` is the **body**: the code that runs, in order.
- `println!` is a **macro** (the `!` tells you so). It prints text and adds a newline. Macros are like functions that write code for you at compile time.
- `"Hello, world!"` is a **string literal**: text inside double quotes.
- `;` ends a statement. Forgetting it is one of the most common beginner errors.

### Comments

Anything after `//` on a line is a comment and is ignored by the compiler:

```rust
fn main() {
    // This line is a comment.
    println!("Hello, world!"); // So is this.
}
```

Use comments to explain *why* something is done, not to repeat what the code already says.

### Printing values

Curly braces `{}` in a string are placeholders for values:

```rust
fn main() {
    let language = "Rust";
    let year = 2015;
    println!("{} was released in {}.", language, year);
    println!("Inline: {language} is fun.");
}
```

`let` creates a variable. You will learn all about variables in the next chapter.

For debugging, `{:?}` prints a value in its debug form:

```rust
fn main() {
    let numbers = [1, 2, 3];
    println!("{:?}", numbers);
}
```

This prints `[1, 2, 3]`.

## Understanding the compiler

Rust's compiler is strict. Let's make a deliberate mistake: remove the closing quote from the string.

```rust,fails
fn main() {
    println!("Hello, world!);
}
```

The compiler reports an error about an unterminated string. Read the message carefully: it shows the line, points at the problem, and often suggests a fix. Learning to read these messages is the single most useful skill in Rust.

## Try it

1. Create a project called `about-me`.
2. Print your name, your favourite food and the number of languages you speak, each on its own line.
3. Print one line using an inline placeholder (`{name}`) and one using positional placeholders (`{}`).
4. Deliberately delete a semicolon and read the error.

## Checkpoint

1. What does `cargo run` do that `rustc` alone does not?
2. What is the difference between `println!("{}", x)` and `println!("{:?}", x)`?
3. Why does Rust start running your program at `main`?
