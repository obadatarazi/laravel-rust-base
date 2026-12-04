<!-- Built from 22 chapter files. Edit the sources, then rebuild. -->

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

---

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

---

# Chapter 2: Variables, Types, Functions and Control Flow

## You will learn

- How `let`, `mut` and `const` create values, and why variables are immutable by default.
- The core types: integers, floats, booleans, characters, tuples and arrays.
- How to write functions and control flow with `if`, `loop`, `while` and `for`.

## Variables are immutable by default

```rust
fn main() {
    let x = 5;
    println!("x = {x}");
}
```

`let` creates a **variable**. Rust makes it *immutable*: once set, it cannot change. This is deliberate. Most bugs come from values changing when nobody expected it.

If you need to change a value, add `mut`:

```rust
fn main() {
    let mut score = 0;
    score += 10;
    score += 5;
    println!("score = {score}");
}
```

Trying to change an immutable variable is a compile error:

```rust,fails
fn main() {
    let x = 5;
    x = 6;
    println!("x = {x}");
}
```

The error says `cannot assign twice to immutable variable`. Add `mut` if you meant to change it.

### Shadowing

You can declare a new variable with the same name. This is called **shadowing**. The new one hides the old one, and it may even have a different type:

```rust
fn main() {
    let spaces = "   ";
    let spaces = spaces.len();
    println!("spaces = {spaces}");
}
```

Shadowing is different from `mut`: it creates a new variable, so the type can change.

### Constants

`const` values are fixed at compile time. They must have a type written out, and their names are written in `SCREAMING_SNAKE_CASE`:

```rust
const MAX_USERS: u32 = 1_000;

fn main() {
    println!("max = {MAX_USERS}");
}
```

The underscore in `1_000` is only for readability.

## Types

Rust is **statically typed**: every value has a type known at compile time. Usually the compiler infers it, but you can write it yourself.

| Type | Meaning | Example |
| --- | --- | --- |
| `i32` | signed integer, 32 bits (the default for integers) | `-7` |
| `u8`, `u32`, `u64` | unsigned integers (never negative) | `255` |
| `f64` | floating-point number (the default for decimals) | `3.14` |
| `bool` | `true` or `false` | `true` |
| `char` | one Unicode character, 4 bytes | `'ع'`, `'🦀'` |

```rust
fn main() {
    let age: u8 = 30;
    let temperature: f64 = -4.5;
    let is_student = false;
    let grade: char = 'A';

    println!("{age} {temperature} {is_student} {grade}");
}
```

### Overflow

An integer has a fixed range. `u8` holds 0 to 255. Going beyond that is **overflow**. In debug builds Rust panics; in release builds it wraps around. Using `checked_add` makes the result explicit:

```rust
fn main() {
    let level: u8 = 250;
    match level.checked_add(10) {
        Some(value) => println!("new level {value}"),
        None => println!("level would overflow"),
    }
}
```

`checked_add` returns an `Option`, which Chapter 5 explains fully.

### Tuples and arrays

A **tuple** groups values of different types. Its size is fixed.

```rust
fn main() {
    let user = ("Ada", 36, true);
    let (name, age, active) = user;
    println!("{name} is {age}, active = {active}");
    println!("first field: {}", user.0);
}
```

An **array** holds values of the same type with a fixed length:

```rust
fn main() {
    let days = ["Mon", "Tue", "Wed"];
    println!("first day: {}", days[0]);
    println!("count: {}", days.len());
}
```

Indexing out of range (`days[10]`) panics at runtime. Later chapters show safer ways.

## Functions

A function takes typed parameters and may return a value. The return type comes after `->`:

```rust
fn add(a: i32, b: i32) -> i32 {
    a + b
}

fn main() {
    let total = add(2, 3);
    println!("total = {total}");
}
```

The last expression in a function is returned **if it has no semicolon**. `a + b` returns the sum. Adding a semicolon, `a + b;`, turns it into a statement that returns nothing, and the compiler will tell you the types do not match.

Use `return` for an early exit:

```rust
fn sign(n: i32) -> &'static str {
    if n < 0 {
        return "negative";
    }
    "zero or positive"
}

fn main() {
    println!("{}", sign(-3));
}
```

`&'static str` is a text reference that lives for the whole program. Chapters 3 and 9 explain it.

## Control flow

### `if` is an expression

`if` produces a value, so you can assign its result:

```rust
fn main() {
    let number = 7;
    let size = if number > 5 { "big" } else { "small" };
    println!("{number} is {size}");
}
```

Both branches must produce the same type.

### `loop`, `while` and `for`

```rust
fn main() {
    // loop runs forever until break; it can return a value
    let mut counter = 0;
    let doubled = loop {
        counter += 1;
        if counter == 4 {
            break counter * 2;
        }
    };
    println!("doubled = {doubled}");

    // while runs while the condition holds
    let mut n = 3;
    while n > 0 {
        println!("countdown {n}");
        n -= 1;
    }

    // for walks through a range or a collection
    for i in 1..=3 {
        println!("step {i}");
    }
}
```

`1..3` excludes 3; `1..=3` includes it. Prefer `for` over `while` when you iterate over something: it cannot forget to advance.

## Try it

1. Write a function `celsius_to_fahrenheit(c: f64) -> f64` using `c * 9.0 / 5.0 + 32.0`.
2. Print a multiplication table for 1 to 5 using nested `for` loops.
3. Use `if` as an expression to print `even` or `odd` for numbers 1 to 10.
4. Try changing an immutable variable and read the error.

## Checkpoint

1. Why is Rust's default immutability useful?
2. What is the difference between shadowing and `mut`?
3. What happens if you add a semicolon after the last line of a function that returns a value?

---

# Chapter 3: Ownership and Borrowing

This is the chapter that makes Rust different. Take your time with it. Every later chapter depends on it.

## You will learn

- The three ownership rules.
- What a **move** is, and when `clone` copies data.
- How **references** (`&T` and `&mut T`) let you use a value without taking it.
- What **slices** are, and why `&str` is so common.

## Why ownership exists

Programs store data in **memory**. Two classic bugs come from getting memory wrong: freeing it twice, or reading it after it is freed. Languages like Java or Python use a garbage collector to clean up automatically, which costs speed. C leaves it to you, which costs safety.

Rust does a third thing. The compiler checks, before your program runs, that every value is freed exactly once and never used after it is freed. It does that with three simple rules.

## The three rules

1. Every value has exactly one **owner**.
2. When the owner goes out of scope, the value is **dropped** (its memory is freed).
3. Ownership can be **moved** to another owner.

### Scope and drop

A **scope** is the code between `{` and `}`:

```rust
fn main() {
    {
        let message = String::from("hello");
        println!("{message}");
    } // message is dropped here
    // message does not exist here
}
```

`String` is a text type that stores its data on the heap (a flexible area of memory). When `message` leaves scope, Rust frees the memory automatically. You never call `free`.

## Moves

Now the surprising part:

```rust,fails
fn main() {
    let first = String::from("Rust");
    let second = first;

    println!("{first}");
}
```

The compiler says `borrow of moved value: first`. Why? `let second = first;` **moved** ownership of the string to `second`. `first` no longer owns anything, so using it is forbidden.

A move is cheap: Rust copies only the small pointer, not the text. It just transfers responsibility.

### Clone when you really need a copy

If you want two independent owners, make a deep copy with `clone`:

```rust
fn main() {
    let first = String::from("Rust");
    let second = first.clone();

    println!("{first} and {second}");
}
```

`clone` can be slow for big data, so use it on purpose, not by reflex.

### Copy types

Simple values such as integers, `bool`, `char` and `f64` are **`Copy`**. Assigning them copies them, and the original stays usable:

```rust
fn main() {
    let a = 42;
    let b = a;
    println!("{a} {b}");
}
```

A rule of thumb: values stored entirely on the stack (small, fixed-size values) are `Copy`. `String` and `Vec` are not.

## Functions and ownership

Passing a value to a function moves it, just like `let`:

```rust,fails
fn consume(text: String) {
    println!("{text}");
}

fn main() {
    let name = String::from("Ada");
    consume(name);
    println!("{name}");
}
```

The function now owns `text`, and it is dropped when the function ends. Usually you do not want that. The next section shows how to lend a value instead.

## References: borrowing

A **reference** lets you use a value without owning it. Write `&` to create one:

```rust
fn length(text: &String) -> usize {
    text.len()
}

fn main() {
    let name = String::from("Ada");
    let size = length(&name);
    println!("{name} has {size} bytes");
}
```

`&name` is a borrow. The function reads the string, then gives it back. `name` is still the owner, and nothing is freed when `length` returns.

### The two borrowing rules

At any moment, for a given value, you may have **either**:

- any number of immutable references (`&T`), **or**
- exactly one mutable reference (`&mut T`).

Never both at once. This single rule prevents data races and many bugs.

```rust
fn add_exclamation(text: &mut String) {
    text.push('!');
}

fn main() {
    let mut greeting = String::from("hello");
    add_exclamation(&mut greeting);
    println!("{greeting}");
}
```

The variable must be declared `mut` for `&mut` to work.

Breaking the rule is an error:

```rust,fails
fn main() {
    let mut data = String::from("hi");
    let reader = &data;
    let writer = &mut data;

    println!("{reader}");
    writer.push('!');
}
```

The error: `cannot borrow data as mutable because it is also borrowed as immutable`. The reader is still used after the writer appears, so the rules are broken.

If the reader is no longer used, the borrow ends early. This is called *non-lexical lifetimes* and it means the compiler is less strict than you might fear:

```rust
fn main() {
    let mut data = String::from("hi");
    let reader = &data;
    println!("{reader}");

    let writer = &mut data;
    writer.push('!');
    println!("{writer}");
}
```

## Slices

A **slice** is a borrowed view of part of a collection. `&str` is a string slice, and `&[T]` is a slice of values:

```rust
fn first_word(text: &str) -> &str {
    match text.find(' ') {
        Some(index) => &text[..index],
        None => text,
    }
}

fn main() {
    let sentence = String::from("hello brave world");
    let word = first_word(&sentence);
    println!("first word: {word}");
}
```

`first_word` accepts `&str`, so it works with a `String` (through `&sentence`) and with a literal such as `"hi there"`. Prefer `&str` and `&[T]` in function parameters: they accept more inputs.

Numbers in a slice can be summed the same way:

```rust
fn total(values: &[i32]) -> i32 {
    let mut sum = 0;
    for value in values {
        sum += value;
    }
    sum
}

fn main() {
    let numbers = vec![4, 8, 15];
    println!("total = {}", total(&numbers));
}
```

`vec!` creates a growable list. Chapter 6 covers it.

## Common mistakes

| Symptom | Cause | Fix |
| --- | --- | --- |
| `use of moved value` | You used a value after moving it | Borrow with `&`, or `clone` when two owners are truly needed |
| `cannot borrow as mutable` | The variable is not `mut` | Declare it with `mut` |
| `cannot borrow as mutable because it is also borrowed as immutable` | Two conflicting borrows overlap | Finish using the first borrow before taking the second |

## Try it

1. Write `fn shout(text: &str) -> String` that returns the text in capitals. Call it twice on the same `String`.
2. Write `fn push_user(list: &mut Vec<String>, name: &str)` and call it from `main`.
3. Reproduce the `use of moved value` error, then fix it two different ways.

## Checkpoint

1. Name the three ownership rules.
2. Why can you use an `i32` after assigning it to another variable, but not a `String`?
3. Why can there not be a `&mut` and a `&` to the same value at the same time?

---

# Chapter 4: Structs, Enums and Pattern Matching

## You will learn

- How to group related data with `struct` and add behaviour with `impl`.
- How `enum` models "one of several possibilities", and how each variant can carry data.
- How `match` and `if let` read those values safely.

## Structs

A **struct** groups named fields:

```rust
struct User {
    name: String,
    email: String,
    active: bool,
}

fn main() {
    let user = User {
        name: String::from("Ada"),
        email: String::from("ada@example.com"),
        active: true,
    };
    println!("{} <{}>", user.name, user.email);
}
```

Every field needs a value, and every field is private to the module by default (Chapter 9 covers privacy). Fields are read with a dot.

To change a field, the whole struct must be `mut`:

```rust
struct Counter {
    value: u32,
}

fn main() {
    let mut counter = Counter { value: 0 };
    counter.value += 1;
    println!("{}", counter.value);
}
```

### Methods with `impl`

Behaviour goes in an `impl` block. A **method** takes `self` as its first parameter. An **associated function** does not, and is called with `::`. `new` is the usual name for a constructor:

```rust
struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    fn new(width: u32, height: u32) -> Self {
        Self { width, height }
    }

    fn area(&self) -> u32 {
        self.width * self.height
    }

    fn make_square(&mut self) {
        self.height = self.width;
    }
}

fn main() {
    let mut shape = Rectangle::new(3, 4);
    println!("area = {}", shape.area());
    shape.make_square();
    println!("square area = {}", shape.area());
}
```

- `&self` borrows the value to read it.
- `&mut self` borrows it to change it (Chapter 3).
- `Self` means "this type" and saves retyping the name.

Field names that match variables can use shorthand: `Self { width, height }` means `Self { width: width, height: height }`.

### Printing structs with `derive`

Rust does not print a struct automatically. Ask for the debug form with `#[derive(Debug)]`:

```rust
#[derive(Debug)]
struct Point {
    x: i32,
    y: i32,
}

fn main() {
    let p = Point { x: 1, y: -2 };
    println!("{p:?}");
    println!("{p:#?}");
}
```

`{p:#?}` prints it across several lines, which is easier to read.

## Enums

An **enum** says: a value is *one* of these variants. Each variant may hold its own data:

```rust,snippet
enum Shape {
    Circle(f64),
    Rectangle { width: f64, height: f64 },
    Dot,
}
```

- `Circle(f64)` holds one number, the radius.
- `Rectangle { ... }` holds named fields.
- `Dot` holds nothing.

Enums are how Rust models "this or that" without `null` or magic numbers.

## Pattern matching with `match`

`match` compares a value against patterns, and runs the branch that fits:

```rust
enum Shape {
    Circle(f64),
    Rectangle { width: f64, height: f64 },
    Dot,
}

fn area(shape: &Shape) -> f64 {
    match shape {
        Shape::Circle(radius) => std::f64::consts::PI * radius * radius,
        Shape::Rectangle { width, height } => width * height,
        Shape::Dot => 0.0,
    }
}

fn main() {
    let shapes = [
        Shape::Circle(1.0),
        Shape::Rectangle { width: 2.0, height: 3.0 },
        Shape::Dot,
    ];
    for shape in &shapes {
        println!("{:.2}", area(shape));
    }
}
```

The key rule: **`match` must be exhaustive**. Every possible variant must be handled. If you add `Triangle` to the enum, the compiler will point at every `match` that needs updating. This is one of Rust's best safety features.

Forgetting a variant is an error:

```rust,fails
enum Light {
    Red,
    Yellow,
    Green,
}

fn action(light: Light) -> &'static str {
    match light {
        Light::Red => "stop",
        Light::Green => "go",
    }
}

fn main() {
    println!("{}", action(Light::Yellow));
}
```

The error reports the missing pattern `Light::Yellow`.

Use `_` to match everything else, when that is really what you want:

```rust
fn main() {
    let code = 404;
    let message = match code {
        200 => "ok",
        404 => "not found",
        _ => "something else",
    };
    println!("{message}");
}
```

### `if let` for one case

When you only care about one variant, `if let` is shorter:

```rust
fn main() {
    let maybe_number: Option<i32> = Some(7);

    if let Some(n) = maybe_number {
        println!("got {n}");
    }
}
```

`Option` is an enum from the standard library. Chapter 5 explains it in depth.

## Destructuring

Patterns also pull values apart. This works with structs, tuples and arrays:

```rust
struct Point {
    x: i32,
    y: i32,
}

fn main() {
    let Point { x, y } = Point { x: 3, y: 9 };
    println!("x={x}, y={y}");

    let (a, b) = (1, 2);
    println!("a={a}, b={b}");
}
```

## Try it

1. Create `struct Book { title: String, pages: u32 }` with a method `is_long(&self) -> bool` that returns `true` when there are more than 300 pages.
2. Create `enum Payment { Cash, Card { last4: String }, Crypto(String) }` and write a function that returns a text description for each variant with `match`.
3. Add a new variant to the enum and see which `match` the compiler complains about.

## Checkpoint

1. What is the difference between a method and an associated function?
2. Why does `match` need to cover every variant?
3. When would you choose `if let` over `match`?

---

# Chapter 5: Option, Result and Error Handling

## You will learn

- Why Rust has no `null`, and how `Option<T>` replaces it.
- How `Result<T, E>` represents success or failure.
- How the `?` operator passes errors up, and when `unwrap` and `expect` are acceptable.

## No null

Many languages let any value be `null`, and crash when you use one by mistake. Rust has no null. When a value might be absent, the type says so:

```rust,snippet
enum Option<T> {
    Some(T),
    None,
}
```

`Option` is a standard enum you have already seen. `Some(5)` holds a value; `None` means nothing is there. Because the type is `Option<i32>` and not `i32`, you cannot use it as a number until you handle the `None` case.

```rust
fn find_age(name: &str) -> Option<u32> {
    match name {
        "Ada" => Some(36),
        "Linus" => Some(55),
        _ => None,
    }
}

fn main() {
    match find_age("Ada") {
        Some(age) => println!("Ada is {age}"),
        None => println!("unknown person"),
    }
}
```

Useful methods on `Option`:

| Method | Does |
| --- | --- |
| `unwrap_or(default)` | Returns the value, or `default` |
| `map(f)` | Transforms the value if present |
| `is_some()` / `is_none()` | Checks which variant it is |
| `ok_or(err)` | Turns `None` into `Err(err)` |

```rust
fn main() {
    let name: Option<&str> = None;
    let shown = name.unwrap_or("guest");
    println!("hello {shown}");

    let doubled = Some(4).map(|n| n * 2);
    println!("{doubled:?}");
}
```

## Result: success or failure

Operations that can fail return `Result<T, E>`:

```rust,snippet
enum Result<T, E> {
    Ok(T),
    Err(E),
}
```

The standard `"42".parse::<i32>()` returns a `Result`, because text might not be a number:

```rust
fn main() {
    match "42".parse::<i32>() {
        Ok(n) => println!("number {n}"),
        Err(e) => println!("error: {e}"),
    }

    match "forty-two".parse::<i32>() {
        Ok(n) => println!("number {n}"),
        Err(e) => println!("error: {e}"),
    }
}
```

## The `?` operator

Handling every error with `match` gets long. The `?` operator says: "if this is `Err`, return it from the current function; if it is `Ok`, give me the value."

```rust
use std::num::ParseIntError;

fn parse_pair(a: &str, b: &str) -> Result<i32, ParseIntError> {
    let x = a.parse::<i32>()?;
    let y = b.parse::<i32>()?;
    Ok(x + y)
}

fn main() {
    println!("{:?}", parse_pair("2", "3"));
    println!("{:?}", parse_pair("2", "three"));
}
```

`?` only works in a function that returns `Result` (or `Option`, for `Option` values). In `main`, you can also return a `Result`:

```rust
use std::num::ParseIntError;

fn main() -> Result<(), ParseIntError> {
    let n: i32 = "10".parse()?;
    println!("n = {n}");
    Ok(())
}
```

## Defining your own errors

For a real application, define an enum of the errors your code can produce. Implement `Display` (human-readable text) so you can print it:

```rust
use std::fmt;

#[derive(Debug)]
enum SignupError {
    EmptyName,
    InvalidAge(i32),
}

impl fmt::Display for SignupError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            SignupError::EmptyName => write!(f, "name cannot be empty"),
            SignupError::InvalidAge(age) => write!(f, "age {age} is not allowed"),
        }
    }
}

fn validate(name: &str, age: i32) -> Result<(), SignupError> {
    if name.is_empty() {
        return Err(SignupError::EmptyName);
    }
    if !(13..=120).contains(&age) {
        return Err(SignupError::InvalidAge(age));
    }
    Ok(())
}

fn main() {
    match validate("", 20) {
        Ok(()) => println!("welcome"),
        Err(e) => println!("error: {e}"),
    }
    if let Err(e) = validate("Ada", 7) {
        println!("error: {e}");
    }
}
```

In production code, many developers use the `thiserror` crate to write this boilerplate for them. The Laravel for Rust base project uses it too (`Cargo.toml`).

## `unwrap` and `expect`

`unwrap()` returns the value, or **panics** (crashes the program) if it is `None` or `Err`. `expect("message")` does the same with a message:

```rust
fn main() {
    let port: u16 = "8080".parse().expect("PORT must be a number");
    println!("port {port}");
}
```

Use them when a failure is a bug you cannot recover from, or in tests and examples. In request handlers and library code, prefer `?` and proper errors. A panic in a web server should never be the normal way to report bad input.

## Try it

1. Write `fn divide(a: f64, b: f64) -> Option<f64>` that returns `None` when `b` is zero.
2. Write `fn parse_price(text: &str) -> Result<f64, std::num::ParseFloatError>` and use `?`.
3. Define an enum `ConfigError` with `Missing(String)` and `Invalid(String)` variants, implement `Display`, and use it in a function that reads a value from a list of key-value pairs.

## Checkpoint

1. What problem does `Option` solve that `null` causes in other languages?
2. What does `?` do when it meets an `Err`?
3. When is `unwrap` acceptable, and when is it a bad idea?

---

# Chapter 6: Collections and Strings

## You will learn

- How `Vec<T>` stores a growable list, and how to read it safely.
- How `HashMap<K, V>` stores key-value pairs.
- Why `String` and `&str` are different, and how to work with text.

## Vec: a growable list

`Vec<T>` (pronounced "vector") stores values of one type in a list that can grow:

```rust
fn main() {
    let mut scores: Vec<u32> = Vec::new();
    scores.push(90);
    scores.push(75);
    scores.push(88);

    let same_idea: Vec<u32> = vec![90, 75, 88];

    println!("count: {}", scores.len());
    println!("same: {}", scores == same_idea);
}
```

`vec![...]` is a shortcut for creating a `Vec` with values.

### Reading safely

Indexing with `[]` panics when the index is out of range. `get` returns an `Option` instead:

```rust
fn main() {
    let scores = vec![90, 75, 88];

    match scores.get(10) {
        Some(score) => println!("score {score}"),
        None => println!("no score at index 10"),
    }

    if let Some(first) = scores.first() {
        println!("first: {first}");
    }
}
```

### Looping

```rust
fn main() {
    let mut names = vec!["Ada", "Linus"];
    names.push("Grace");

    for name in &names {
        println!("hello {name}");
    }

    for name in names.iter_mut() {
        *name = "friend";
    }
    println!("{names:?}");
}
```

`&names` borrows the list for reading. `iter_mut` borrows each element for changing. The `*` dereferences the reference so you can assign through it. Chapter 8 covers iterators in depth.

Removing an element returns it: `names.pop()` removes the last one, and `names.remove(index)` removes a chosen one.

## HashMap: keys and values

A `HashMap` finds values by key quickly. It lives in `std::collections`:

```rust
use std::collections::HashMap;

fn main() {
    let mut stock: HashMap<String, u32> = HashMap::new();

    stock.insert(String::from("apple"), 5);
    stock.insert(String::from("pear"), 2);

    let apples = stock.get("apple");
    println!("apples: {apples:?}");

    *stock.entry(String::from("pear")).or_insert(0) += 10;
    println!("pears: {}", stock["pear"]);
}
```

`entry(key).or_insert(default)` is the idiomatic way to "insert if missing, then update". It appears constantly in real code.

Counting words is a classic example:

```rust
use std::collections::HashMap;

fn main() {
    let text = "the cat and the hat";
    let mut counts: HashMap<&str, u32> = HashMap::new();

    for word in text.split_whitespace() {
        *counts.entry(word).or_insert(0) += 1;
    }

    println!("the: {}", counts["the"]);
}
```

## String and &str

Rust has two text types, and the difference matters:

| Type | Owned? | Where it lives | Typical use |
| --- | --- | --- | --- |
| `String` | Yes | Heap, growable | Text you build or store |
| `&str` | No (borrowed) | Anywhere | Text you only read, including literals |

```rust
fn main() {
    let literal: &str = "hello";          // borrowed, fixed
    let mut owned = String::from(literal); // owned, can grow
    owned.push_str(", world");
    println!("{owned}");
}
```

Convert with `String::from` or `.to_string()`, and go back with `&owned` or `owned.as_str()`.

Use `&str` in function parameters so callers can pass either type.

### Building text

`format!` builds a `String` without printing it:

```rust
fn main() {
    let first = "Ada";
    let last = "Lovelace";
    let full = format!("{first} {last}");
    println!("{full} has {} characters", full.len());
}
```

### Characters are not bytes

`len()` counts **bytes**, not characters. Arabic and emoji use several bytes each. To iterate over characters, use `chars()`:

```rust
fn main() {
    let word = "مرحبا";
    println!("bytes: {}", word.len());
    println!("characters: {}", word.chars().count());

    for ch in "🦀 Rust".chars() {
        print!("[{ch}]");
    }
    println!();
}
```

Slicing a string at a byte index that splits a character panics, so prefer `chars()` for character-level work.

## Try it

1. Store five numbers in a `Vec`, then print the largest one without sorting (hint: loop and compare, or use `iter().max()`).
2. Build a `HashMap<String, Vec<String>>` that groups names by their first letter.
3. Count the characters and the bytes of your own name, including any non-English letters.

## Checkpoint

1. Why does `get` return an `Option` while `[]` panics?
2. What is the difference between `String` and `&str`, and which should a function parameter usually be?
3. What does `*counts.entry(word).or_insert(0) += 1` do in one line?

---

# Chapter 7: Traits and Generics

## You will learn

- How a **trait** describes shared behaviour, similar to an interface.
- How **generics** write one function that works for many types.
- How trait bounds (`T: Trait`) keep generic code safe.

## Traits: shared behaviour

A trait lists methods a type must provide:

```rust
trait Greet {
    fn name(&self) -> String;

    fn greeting(&self) -> String {
        format!("Hello, {}!", self.name())
    }
}

struct Person {
    first: String,
}

impl Greet for Person {
    fn name(&self) -> String {
        self.first.clone()
    }
}

fn main() {
    let p = Person { first: String::from("Ada") };
    println!("{}", p.greeting());
}
```

- `name` has no body: each type must write it.
- `greeting` has a **default body**, which types may use as-is or override.

## Traits you already use

Many standard traits appear everywhere:

| Trait | Gives you | Example |
| --- | --- | --- |
| `Debug` | `{:?}` printing | `#[derive(Debug)]` |
| `Clone` | `.clone()` | `#[derive(Clone)]` |
| `PartialEq` | `==` and `!=` | `#[derive(PartialEq)]` |
| `Display` | `{}` printing | implemented by hand (Chapter 5) |
| `Default` | `T::default()` | `#[derive(Default)]` |

`#[derive(...)]` writes the implementation for you when the fields support it.

```rust
#[derive(Debug, Clone, PartialEq, Default)]
struct Settings {
    dark_mode: bool,
    font_size: u32,
}

fn main() {
    let a = Settings::default();
    let b = a.clone();
    println!("{:?} equal = {}", a, a == b);
}
```

## Generics

A **generic** function works with any type, written as a placeholder in angle brackets:

```rust
fn first<T>(items: &[T]) -> Option<&T> {
    items.first()
}

fn main() {
    println!("{:?}", first(&[10, 20]));
    println!("{:?}", first(&["a", "b"]));
}
```

The compiler creates a specialised version for each type you use. This is called **monomorphisation**, and it costs no speed at runtime.

### Trait bounds

A generic function that does something with `T` needs a bound, telling the compiler what `T` can do:

```rust
use std::fmt::Display;

fn show_all<T: Display>(items: &[T]) {
    for item in items {
        println!("- {item}");
    }
}

fn main() {
    show_all(&["apples", "pears"]);
    show_all(&[1, 2, 3]);
}
```

Without `T: Display`, the compiler would reject `{item}`, because it cannot assume every type can be printed.

Several bounds use `+`. A `where` clause keeps long signatures readable:

```rust
use std::fmt::{Debug, Display};

fn describe<T>(value: T) -> String
where
    T: Debug + Display,
{
    format!("{value} / {value:?}")
}

fn main() {
    println!("{}", describe(42));
}
```

### Using a bound the wrong way

```rust,fails
fn largest<T>(items: &[T]) -> &T {
    let mut best = &items[0];
    for item in items {
        if item > best {
            best = item;
        }
    }
    best
}

fn main() {
    println!("{}", largest(&[3, 9, 4]));
}
```

The compiler says the operator `>` cannot be applied to `&T`, because it does not know that `T` can be compared. Add the bound `T: PartialOrd` and it works:

```rust
fn largest<T: PartialOrd>(items: &[T]) -> &T {
    let mut best = &items[0];
    for item in items {
        if item > best {
            best = item;
        }
    }
    best
}

fn main() {
    println!("{}", largest(&[3, 9, 4]));
}
```

## `impl Trait` and `dyn Trait`

When you only need "something that implements this trait", write `impl Trait` in parameters:

```rust
trait Speak {
    fn speak(&self) -> &'static str;
}

struct Dog;
struct Cat;

impl Speak for Dog {
    fn speak(&self) -> &'static str { "Woof" }
}
impl Speak for Cat {
    fn speak(&self) -> &'static str { "Meow" }
}

fn talk(animal: &impl Speak) {
    println!("{}", animal.speak());
}

fn main() {
    talk(&Dog);
    talk(&Cat);
}
```

To store *different* types together, use a trait object, `Box<dyn Trait>`, which decides the method at runtime:

```rust
trait Speak {
    fn speak(&self) -> &'static str;
}

struct Dog;
struct Cat;

impl Speak for Dog {
    fn speak(&self) -> &'static str { "Woof" }
}
impl Speak for Cat {
    fn speak(&self) -> &'static str { "Meow" }
}

fn main() {
    let animals: Vec<Box<dyn Speak>> = vec![Box::new(Dog), Box::new(Cat)];
    for animal in &animals {
        println!("{}", animal.speak());
    }
}
```

`impl Trait` is faster and resolved at compile time. `dyn Trait` is more flexible at the cost of one extra indirection. Start with `impl Trait`.

## Try it

1. Write a trait `Area` with `fn area(&self) -> f64`. Implement it for two structs and write `fn print_area(shape: &impl Area)`.
2. Write `fn print_all<T: Debug>(items: &[T])` and call it with numbers and strings.
3. Put a `Box<dyn Area>` for each shape in one `Vec` and sum their areas.

## Checkpoint

1. What is the difference between a trait and a generic?
2. Why does `T: Display` appear in a bound?
3. When would you choose `dyn Trait` over `impl Trait`?

---

# Chapter 8: Closures and Iterators

## You will learn

- How a **closure** is a small, unnamed function that can capture variables.
- How **iterators** process a sequence step by step, lazily.
- How `map`, `filter`, `fold` and `collect` combine into clear pipelines.

## Closures

A closure is written with `|parameters| body`:

```rust
fn main() {
    let add_one = |x: i32| x + 1;
    println!("{}", add_one(4));
}
```

Types on closure parameters are optional when the compiler can infer them. Closures can use variables from the place they were written, which is called **capturing**:

```rust
fn main() {
    let bonus = 10;
    let with_bonus = |score: u32| score + bonus;
    println!("{}", with_bonus(75));
}
```

A closure can also be passed to a function. Generic bounds describe what it is:

- `Fn` reads captured values.
- `FnMut` changes them.
- `FnOnce` consumes them, and can be called only once.

```rust
fn apply_twice<F: Fn(i32) -> i32>(f: F, value: i32) -> i32 {
    f(f(value))
}

fn main() {
    println!("{}", apply_twice(|x| x * 3, 2));
}
```

Use `move` to take ownership of captured values, which is needed when a closure outlives the current scope, such as in a new thread (Chapter 10):

```rust
fn main() {
    let label = String::from("report");
    let show = move || println!("{label}");
    show();
}
```

## Iterators

An **iterator** produces a sequence of values, one at a time. Iterators are **lazy**: nothing happens until something consumes them.

```rust
fn main() {
    let numbers = vec![1, 2, 3];

    let mut it = numbers.iter();
    println!("{:?}", it.next());
    println!("{:?}", it.next());
}
```

`next()` returns `Option<&T>`: `Some` for each value, then `None` at the end.

`for` loops use iterators under the hood:

```rust
fn main() {
    let names = ["Ada", "Linus"];
    for name in names.iter() {
        println!("{name}");
    }
}
```

## Adapters and consumers

**Adapters** change an iterator and return a new one. **Consumers** finish it and return a result.

| Kind | Method | Does |
| --- | --- | --- |
| adapter | `map(f)` | Transforms each value |
| adapter | `filter(p)` | Keeps values where `p` is true |
| adapter | `enumerate()` | Pairs each value with its index |
| adapter | `take(n)` | Keeps the first `n` values |
| consumer | `collect()` | Gathers values into a `Vec`, `String`, `HashMap`, and so on |
| consumer | `sum()`, `count()`, `max()` | Summarises the values |
| consumer | `fold(init, f)` | Accumulates a single value |

Here is a typical pipeline:

```rust
fn main() {
    let scores: Vec<u32> = vec![42, 77, 91, 58, 85];

    let passing: Vec<u32> = scores
        .iter()
        .filter(|&&s| s >= 60)
        .map(|s| s + 5)
        .collect();

    println!("{passing:?}");
}
```

`filter` receives a reference to a reference, which is why the pattern is `|&&s|`. Read it as "dereference twice to get the number".

Summing and counting:

```rust
fn main() {
    let prices = [12.5, 3.0, 7.25];
    let total: f64 = prices.iter().sum();
    let expensive = prices.iter().filter(|p| **p > 5.0).count();

    println!("total = {total:.2}, expensive items = {expensive}");
}
```

Accumulating with `fold`:

```rust
fn main() {
    let words = ["hello", "brave", "world"];
    let sentence = words.iter().fold(String::new(), |mut acc, word| {
        if !acc.is_empty() {
            acc.push(' ');
        }
        acc.push_str(word);
        acc
    });
    println!("{sentence}");
}
```

Use `enumerate` when you need positions:

```rust
fn main() {
    let steps = ["install", "configure", "deploy"];
    for (index, step) in steps.iter().enumerate() {
        println!("{}. {step}", index + 1);
    }
}
```

## Why iterators instead of loops?

Both compile to very similar machine code. Iterators are preferred because:

- the intent is visible in one chain (filter, transform, collect);
- there is no index to get wrong;
- the compiler can check types at each step.

Write a plain loop when it reads more clearly, such as when you update several variables at once.

## Try it

1. Given `let numbers = vec![3, 8, 1, 9, 4];`, produce a `Vec` of the squares of the even numbers.
2. Given a `Vec<String>` of names, collect only the names longer than 3 characters into a new `Vec<&str>`.
3. Use `fold` to find the longest word in a sentence.

## Checkpoint

1. What does "lazy" mean for iterators?
2. What is the difference between an adapter and a consumer?
3. Why does `filter` often need `|&x|` or `|&&x|` patterns?

---

# Chapter 9: Lifetimes, Smart Pointers, Modules and Tests

## You will learn

- What a **lifetime** is and why the compiler asks for one.
- The smart pointers `Box`, `Rc` and `RefCell`, and when to use each.
- How to split code into **modules**, use **crates**, and write **tests**.

## Lifetimes

A reference must never outlive the value it points to. A **lifetime** is the span of code during which a reference is valid. Most of the time the compiler works it out. Sometimes you must name it:

```rust,fails
fn longest(a: &str, b: &str) -> &str {
    if a.len() > b.len() { a } else { b }
}

fn main() {
    println!("{}", longest("hi", "there"));
}
```

The compiler asks for a lifetime specifier, because it cannot tell whether the result borrows from `a` or from `b`. Name the lifetime `'a` to say: the result lives no longer than the shorter of the inputs.

```rust
fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() > b.len() { a } else { b }
}

fn main() {
    let first = String::from("long string");
    let result;
    {
        let second = String::from("xyz");
        result = longest(first.as_str(), second.as_str());
        println!("inside: {result}");
    }
    println!("outside block, first is still valid: {first}");
}
```

Now the bug the lifetime prevents:

```rust,fails
fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() > b.len() { a } else { b }
}

fn main() {
    let first = String::from("long string");
    let result;
    {
        let second = String::from("xyz");
        result = longest(first.as_str(), second.as_str());
    }
    println!("{result}");
}
```

`second` is dropped at the end of the inner block, but `result` may still point to it. The compiler refuses. In practice, lifetimes are rarely written by hand: structs that hold references and functions returning references are the usual cases.

## Smart pointers

A **smart pointer** owns data on the heap and adds behaviour. Three matter most.

### `Box<T>`: one owner, on the heap

`Box` puts a value on the heap. Use it for recursive types or large values you want to move cheaply:

```rust
enum List {
    Node(i32, Box<List>),
    Empty,
}

fn sum(list: &List) -> i32 {
    match list {
        List::Node(value, rest) => value + sum(rest),
        List::Empty => 0,
    }
}

fn main() {
    let list = List::Node(1, Box::new(List::Node(2, Box::new(List::Empty))));
    println!("sum = {}", sum(&list));
}
```

Without `Box`, the size of `List` would be infinite and the compiler would refuse it.

### `Rc<T>`: many owners, one thread

`Rc` (reference counted) lets several owners share a value. The value is freed when the last owner is dropped:

```rust
use std::rc::Rc;

fn main() {
    let shared = Rc::new(String::from("config"));
    let a = Rc::clone(&shared);
    let b = Rc::clone(&shared);

    println!("owners: {}", Rc::strong_count(&shared));
    println!("{a} {b}");
}
```

`Rc::clone` increases the count; it does not copy the string. Use `Arc` instead when threads share data (Chapter 10).

### `RefCell<T>`: changing a shared value

Rust's borrowing rules are checked at compile time. `RefCell` moves the check to runtime, so you can mutate through a shared reference. Use it sparingly, because a violation panics:

```rust
use std::cell::RefCell;

fn main() {
    let count = RefCell::new(0);
    *count.borrow_mut() += 1;
    *count.borrow_mut() += 1;
    println!("count = {}", count.borrow());
}
```

## Modules

A **module** groups related code. Items are private unless marked `pub`:

```rust
mod billing {
    pub struct Invoice {
        pub total: u32,
        paid: bool,
    }

    impl Invoice {
        pub fn new(total: u32) -> Self {
            Self { total, paid: false }
        }

        pub fn is_paid(&self) -> bool {
            self.paid
        }
    }
}

use billing::Invoice;

fn main() {
    let invoice = Invoice::new(120);
    println!("total {} paid {}", invoice.total, invoice.is_paid());
}
```

- `pub` exposes an item to code outside its module.
- `use` brings a path into scope so you do not repeat it.
- `paid` is private, so outside code must use `is_paid()`. This keeps invariants safe.

Modules can live in files. `mod users;` in `main.rs` looks for `src/users.rs` or `src/users/mod.rs`. Laravel for Rust projects use this everywhere (see Chapter 11).

## Crates and Cargo

A **crate** is a unit of compilation: a binary (`main.rs`) or a library (`lib.rs`). A **package** is a folder with a `Cargo.toml` and one or more crates.

Add a dependency from the command line:

```bash
cargo add serde --features derive
cargo add serde_json
```

Cargo records them in `Cargo.toml` and downloads them. `Cargo.lock` pins the exact versions; commit it for applications.

## Tests

Rust has testing built in. Put unit tests in the same file, inside a `tests` module marked `#[cfg(test)]`:

```rust
fn add(a: i32, b: i32) -> i32 {
    a + b
}

fn is_adult(age: u32) -> bool {
    age >= 18
}

fn main() {
    println!("{}", add(2, 2));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds_numbers() {
        assert_eq!(add(2, 3), 5);
    }

    #[test]
    fn adults_are_eighteen_or_older() {
        assert!(is_adult(18));
        assert!(!is_adult(17));
    }
}
```

Run them with:

```bash
cargo test
```

`#[cfg(test)]` means the test code is compiled only for tests, so it does not bloat your program. Integration tests live in a `tests/` folder and use your crate from outside, the way the Laravel project's tests do in Part II.

## Try it

1. Write `fn first_word<'a>(text: &'a str) -> &'a str` that returns the first word.
2. Build a `Box`-based linked list of three numbers and print their sum.
3. Create a module `shop` with a private `Cart` struct and public methods `add_item` and `total`. Write tests for both.

## Checkpoint

1. Why does `longest` need a lifetime annotation? What does `'a` promise about the returned reference?
2. When do you choose `Rc` over `Box`?
3. What is the difference between `pub` and a private item in a module?

---

# Chapter 10: Concurrency and Async

## You will learn

- How to run work on several threads with `std::thread`.
- How channels pass messages safely between threads.
- How `Arc` and `Mutex` share mutable data, and what `async`/`await` adds on top.

## Threads

A **thread** runs code alongside other code. `thread::spawn` starts one, and `join` waits for it to finish:

```rust
use std::thread;

fn main() {
    let handle = thread::spawn(|| {
        for i in 1..=3 {
            println!("worker {i}");
        }
    });

    println!("main keeps going");
    handle.join().unwrap();
}
```

The output order can change from run to run. That is the nature of threads.

To use a value from `main` inside the thread, move it in:

```rust
use std::thread;

fn main() {
    let name = String::from("Ada");
    let handle = thread::spawn(move || {
        println!("hello {name}");
    });
    handle.join().unwrap();
}
```

Without `move`, the closure would borrow `name`, and the compiler would refuse, because the thread might outlive `name`.

## Channels: passing messages

A **channel** has a sender and a receiver. Share data by sending it rather than by sharing memory:

```rust
use std::sync::mpsc;
use std::thread;

fn main() {
    let (tx, rx) = mpsc::channel();

    for id in 0..3 {
        let tx = tx.clone();
        thread::spawn(move || {
            tx.send(id * 10).unwrap();
        });
    }
    drop(tx);

    let mut results: Vec<i32> = rx.iter().collect();
    results.sort();
    println!("{results:?}");
}
```

`mpsc` means multiple producers, single consumer. `drop(tx)` matters: the receiver ends its loop only when every sender is gone.

## Shared state: `Arc` and `Mutex`

When threads must update the same value, combine two types:

- `Mutex<T>` allows one thread at a time to change `T`. Call `lock()` to get access; the lock releases when the guard goes out of scope.
- `Arc<T>` is `Rc` that is safe across threads (atomic reference counting).

```rust
use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    let counter = Arc::new(Mutex::new(0));
    let mut handles = Vec::new();

    for _ in 0..5 {
        let counter = Arc::clone(&counter);
        handles.push(thread::spawn(move || {
            let mut n = counter.lock().unwrap();
            *n += 1;
        }));
    }

    for handle in handles {
        handle.join().unwrap();
    }

    println!("result: {}", *counter.lock().unwrap());
}
```

The output is always `result: 5`. Each thread waits its turn at the lock.

Using `Rc` instead of `Arc` is rejected, because `Rc`'s counter is not safe across threads:

```rust,fails
use std::rc::Rc;
use std::sync::Mutex;
use std::thread;

fn main() {
    let counter = Rc::new(Mutex::new(0));
    let c = Rc::clone(&counter);
    let handle = thread::spawn(move || {
        *c.lock().unwrap() += 1;
    });
    handle.join().unwrap();
}
```

The error says `Rc<Mutex<i32>>` cannot be sent between threads safely. The compiler stops a data race before it can happen. This is what people mean by *fearless concurrency*.

## Async and await

Threads are heavy: each one has its own stack. For thousands of network connections, Rust uses **async** instead. An `async fn` returns a *future*, a value that completes later. `.await` waits for it without blocking the thread.

Rust's standard library defines futures but not a runtime that runs them. Real projects use a runtime such as **Tokio**, which Laravel for Rust is built on:

```rust,snippet
use std::time::Duration;

async fn fetch_price(item: &str) -> u32 {
    tokio::time::sleep(Duration::from_millis(100)).await;
    if item == "coffee" { 4 } else { 10 }
}

#[tokio::main]
async fn main() {
    let (a, b) = tokio::join!(fetch_price("coffee"), fetch_price("tea"));
    println!("{} {}", a, b);
}
```

Both lookups wait at the same time, so the whole program takes about 100 ms rather than 200 ms. The `#[tokio::main]` attribute starts the runtime. This block is a snippet because it needs the `tokio` crate, which you would add with `cargo add tokio --features full`.

Rules to remember:

- Do not block inside async code. A long synchronous loop or `std::thread::sleep` stalls every task on that thread. Use `tokio::time::sleep` instead.
- Async functions do nothing until awaited or spawned.
- Locks held across an `.await` can deadlock. Keep the guard short, or use `tokio::sync::Mutex`.

## Choosing the tool

| Situation | Use |
| --- | --- |
| A few heavy jobs running in parallel | Threads, `thread::spawn` |
| Passing results from workers to one place | Channels, `mpsc` |
| Shared counter or cache | `Arc<Mutex<T>>` |
| Many waiting network requests | `async`/`await` with a runtime |

## Try it

1. Spawn four threads that each compute the square of a number. Collect the results through a channel and print them sorted.
2. Use `Arc<Mutex<Vec<String>>>` so that three threads each push their name into the list. Print the list after joining.
3. Compare the two `tokio::join!` total time with a sequential version using two `.await` calls.

## Checkpoint

1. Why does `move` appear in `thread::spawn` closures?
2. What is the difference between `Rc` and `Arc`?
3. Why should you never block inside async code?

---

**Part I complete.** You now know the Rust language itself. Part II applies it to Laravel for Rust, starting with the framework's layout in Chapter 11.

---

# Chapter 11: A Tour of Laravel for Rust

## You will learn

- What Laravel for Rust is, and how it relates to PHP Laravel, Axum and Tokio.
- How this project is laid out, and which folder owns which job.
- How a request travels from the network to your handler and back.

## What Laravel for Rust is

Laravel for Rust is a full-stack web framework. It is built on **Axum** (the HTTP layer) and **Tokio** (the async runtime) that you met in Chapter 10. On top of them it adds the features that PHP Laravel developers know: routing, middleware, sessions, validation, an ORM, migrations, queues, mail, testing helpers and a command-line tool.

It is **beta** software. The framework's own documentation says releases before 1.0 may change APIs. This book uses version 0.1.4, which this project depends on, and it teaches only APIs documented for that version.

The rule of this book: **never guess an API**. When in doubt, read the framework's bundled Markdown guides. They are shipped inside the crate at `~/.cargo/registry/src/.../laravel-rust-0.1.4/docs`. The project's AI assistant guide points to the same place.

## Your first project

You need Rust 1.99 or later, Node.js (for the frontend tools) and Git. Then:

```bash
laravel new my-app --rust
cd my-app
laravel dev
```

`laravel new --rust` creates the project, the `.env` file with a generated `APP_KEY`, and installs the frontend. `laravel dev` starts the server, a queue worker and the Vite frontend server. Visit `http://127.0.0.1:8000`.

The CLI is the `laravel` command. Two you will use constantly:

| Command | Purpose |
| --- | --- |
| `laravel route:list` | Lists every route, with its handler and middleware (`-v`) |
| `laravel migrate` | Runs database migrations that have not run yet |

Every other command is listed by `laravel list`.

## The project layout

This repository is the **laravel-rust-base** starter. Its layout follows the framework's conventions and adds a backend pattern modelled on the AromaCare Laravel PHP project. The important folders:

```text
src/
├── app.rs          configures the application: routes, middleware, errors, migrations
├── main.rs         starts the application
├── routes/         api.rs, web.rs, channels.rs: lists of URIs
├── http/
│   ├── handlers/   one module per resource: index, show, store, update, destroy
│   ├── requests/   validated input structs
│   ├── resources/  JSON shape of each model
│   ├── query_filter/ allow-listed filters, sorting and paging
│   ├── middleware/ admin gate, permission checks, locale
│   └── docs/       OpenAPI schemas
├── actions/        domain work: the functions handlers call
├── models/         database models, each with its factory and policy
├── events/ listeners/ jobs/ mail/   background and messaging code
├── config/         configuration structs
└── i18n/           languages
database/
├── migrations/     forward-only schema changes
lang/               en.json and ar.json translations
tests/              feature tests (HTTP level)
docs/               this project's own documentation
```

The single most useful habit: **handlers stay thin, actions do the work**. A handler reads typed input, calls one action, and returns a response.

## The request flow

When a client calls `POST /api/admin/examples` with a JSON body, the request passes these steps (see `docs/02-request-flow.md` in the project):

1. **Routing.** `src/routes/api.rs` matches the URI. Laravel adds the `/api` prefix.
2. **Middleware.** The admin group checks the kill switch, the bearer token, the admin user, and the permission.
3. **Extraction.** Handler arguments are built from the request. `Valid<T>` validates the body. If validation fails, the handler never runs.
4. **Handler.** Calls an action in `src/actions/`.
5. **Response.** The resource shapes the data; `api_base::created` wraps it in the JSON envelope.
6. **Errors.** Any error on `/api/*` becomes `{ "success": false, "error": ... }`.

This sequence is the heart of the framework. Every later chapter adds one step to it.

## Configuration

`.env` holds values that differ between machines and servers: database URL, API settings, secrets. Never commit it. Non-secret configuration lives in `src/config/` and is read through the framework's `config` helpers rather than scattered `env` calls.

The default database in this project is SQLite:

```ini
DB_CONNECTION=sqlite
DATABASE_URL=sqlite://storage/app/database.sqlite?mode=rwc
```

Framework docs describe PostgreSQL and MySQL too. You switch by changing the `database-*` feature on `laravel-rust` in `Cargo.toml`.

## Try it

1. Run `laravel new` and open the generated folder.
2. Run `laravel route:list` and find the route for `/api/examples`.
3. Open `src/app.rs` and list the four things `configure()` registers.

## Checkpoint

1. Which two Rust libraries is Laravel for Rust built on?
2. What is the job of a handler, and what is the job of an action?
3. Where do you read the framework's documentation when you are unsure of an API?

---

# Chapter 12: Routing and Handlers

## You will learn

- How to register routes with `route.get`, `route.post` and friends.
- How handlers receive their inputs through typed **arguments** (extractors).
- How `resource!` creates the standard CRUD routes, and how to link to a route by its handler.

## Routes are a list

A route file is a function that receives a `Router`. In this project, `src/routes/api.rs` holds the routes for `/api`:

```rust,laravel
use laravel::prelude::*;

pub fn routes(route: &mut Router) {
    route.get("/version", version::show);
    route.get("/ping", ping::show);
}
```

Each line pairs a **method**, a **URI** and a **handler**. The router methods are `get`, `post`, `put`, `patch`, `delete` and `options`. A `GET` route also answers `HEAD`.

Closures are allowed for quick pages:

```rust,laravel
route.get("/greeting", async || "Hello World");
```

Real applications point routes at **handlers** in their own modules, which keeps route files short.

## Handlers

A handler is an `async` function in `src/http/handlers/`. Its arguments tell Laravel what it needs:

```rust,laravel
use laravel::prelude::*;

pub async fn show(Params(id): Params<u64>) -> String {
    format!("User {id}")
}
```

`Params<u64>` parses the `{id}` part of the URI into a `u64`. If it does not parse, the request gets a `404` and the handler never runs.

The most common extractors:

| Argument | What it gives you |
| --- | --- |
| A model, such as `Example` | The row named by the route parameter, or a `404` |
| `Authenticated<User>` | The logged-in user, or a redirect for guests |
| `Valid<T>` | The request body, validated into `T` (Chapter 13) |
| `Query<T>` | The query string, parsed into a filter struct |
| `Params<T>` | Route parameters, typed |
| `Inject<T>` | A service from the container |
| `Request`, `Session` | The raw request, or the session on `web` routes |

Two rules to remember:

1. `Valid<T>` and `Request` both read the body, and a body can be read once. Put a body-reading argument **last**.
2. If a handler fails to compile with "this function can't handle requests", add `#[debug_handler]` above it. The compiler then points at the wrong argument.

## Route parameters and models

A parameter in braces becomes a handler argument. When the type is a model, Laravel finds the row for you:

```rust,laravel
route.get("/examples/{example}", examples::show);
```

```rust,laravel
pub async fn show(example: Example) -> Json<ExampleResource> {
    // example was loaded from the database, or the request already got a 404
    todo!()
}
```

Restrict a parameter when you need a particular key. This project routes `GET /api/examples/slug/{example:slug}` so the example is found by its slug. Chapter 14 covers route keys.

## Resource routes

Most resources need the same seven actions: `index`, `create`, `store`, `show`, `edit`, `update`, `destroy`. The `resource!` macro registers those in one line:

```rust,laravel
use laravel::routing::resource;

use crate::http::handlers::api::examples;

resource!(examples::{index, show});
```

This registers only `index` and `show`. Naming the module alone (`resource!(examples)`) registers all the actions it defines. The module name is the route's name, so keep it short and in the plural (`examples`, `categories`).

Attach middleware to some actions only:

```rust,laravel
resource!(categories)
    .middleware_for([Action::Index, Action::Show], can(Ability::Show))
    .middleware_for([Action::Store], can(Ability::Create));
```

## Linking by handler

Hard-coded URLs break when a route moves. Instead, link to the **handler**:

```rust,laravel
let url = route!(examples::show, &example)?; // http://…/api/examples/42
let response = redirect!(examples::show, &example);
```

If you rename or remove the handler, the compiler finds every `route!` and `redirect!` that uses it. That is a safety net you do not get with string URLs.

## Groups, prefixes and middleware

Group routes that share a prefix or middleware. The admin API is the project's real example:

```rust,laravel
route
    .prefix("/admin")
    .middleware(ensure_admin_api_enabled)
    .group(admin::routes);
```

Everything inside `admin::routes` is under `/api/admin` and passes the middleware first. Chapter 15 covers the admin protection in detail.

Use `route.get("/about", …)` for a page with no logic, and `route.view` or `route.inertia` for template-only pages (see the framework's `routing.md`).

## Checking your routes

The routes are the contract of your application, so check them often:

```bash
laravel route:list
laravel route:list -v          # with middleware
laravel route:list --path=examples
```

The project's tests compare `route:list` with the OpenAPI document, so a route that exists but is undocumented fails the build (Chapter 19).

## Try it

1. Add a `GET /api/hello/{name}` route that returns `format!("Hello, {name}")`. Use `Params<String>`.
2. Run `laravel route:list` and find your route.
3. Make the handler take a second argument of type `Query<T>` and watch what changes in the list.

## Checkpoint

1. What does `Params<u64>` do when the URI contains `abc`?
2. Why must `Valid<T>` be the last argument?
3. Why is `route!(examples::show, &example)` safer than writing `/api/examples/42` by hand?

---

# Chapter 13: Validation and Requests

## You will learn

- How to describe a request's input as a Rust struct with `#[laravel::input]`.
- How to attach rules with `#[validate(...)]`, and why every input struct needs a `who may submit` rule.
- How validation errors reach the user, and how translations (`lang/en.json`, `lang/ar.json`) fit in.

## The idea

A client can send anything. A price can be negative, a name can be empty, an email can be nonsense. Validation checks the input **before** your code uses it. In Laravel for Rust you describe the input as a struct, and the framework runs the rules before your handler starts. Your handler receives only input that passes.

Compare this with Chapter 5: rules turn "parse and hope" into "typed and checked".

## An input struct

```rust,laravel
use laravel::prelude::*;

use crate::models::Post;

#[laravel::input(fills = Post)]
#[validate(anyone)]
pub struct StorePost {
    #[validate(required, max_length(255), unique(Post::title))]
    title: String,
    #[validate(required)]
    body: String,
}
```

Three things to notice:

1. `#[laravel::input(fills = Post)]` derives deserialisation and validation, and lets the struct fill a `Post` when you create one.
2. `#[validate(anyone)]` says who may submit the form. **Every** request-validated struct needs one of: `anyone`, `authenticated`, or an `authorize` function. A struct without one does not compile. This is a deliberate safety rule.
3. Each field's rules run in the order written. `required` first is a good habit.

A `String` field already rejects non-text. A `u32` field already rejects negative numbers and numbers too large for it. You only add rules for the *business* meaning.

## The handler

`Valid<T>` validates the body. It must be the last argument:

```rust,laravel
use laravel::model::create;
use laravel::prelude::*;

pub async fn store(Valid(form): Valid<StorePost>) -> laravel::Result<Redirect> {
    let post = create!(Post { ..form }).await?;

    Ok(redirect!(show, post.id))
}
```

If the input is invalid:

- a **form** request is redirected back with the errors and the old input;
- an **API** request gets a `422` response with a list of errors.

In this project's API, the `422` body looks like this:

```json
{
  "success": false,
  "error": "<a short message, translated>",
  "errors": { "title": ["<the message for the title rule>"] }
}
```

The text of each message depends on the user's language (below). The shape is what the project's envelope promises (`docs/05-api-json.md`). Check the exact output yourself with a test, rather than trusting this example.

## Common rules

| Rule | Meaning |
| --- | --- |
| `required` | The field must be present and not empty |
| `max_length(n)` | At most `n` characters |
| `unique(Model::column)` | No other row has this value |
| `unique(...)` with `ignore = route("…")` | Ignores the row being updated, so it can keep its own value |

The framework's `validation.md` lists rules for numbers, dates, formats such as email, files, database records, passwords and conditional rules. Look there before writing your own.

## Partial updates with `Sometimes<T>`

A `PUT` may send only some fields. Mark those fields `Sometimes<T>` so a missing field keeps its old value. This project uses that pattern for `UpdateExampleRequest` and similar update requests.

Create requests and update requests are usually two structs, because the first needs required fields and the second does not.

## Query strings: `Query<T>`

Filters come from the URL, such as `?search=foo&sort=title&limit=20`. They use `Query<T>` with a `#[laravel::query]` struct. The project's filter pattern is stricter than plain parsing:

- unknown sort columns are dropped, not an error;
- `limit` is clamped to 1 to 200;
- every filter is listed in a catalog that also feeds the OpenAPI documentation.

Chapter 18 builds one.

## Translations

Validation messages come from translation keys such as `validation.required` and `validation.max_length`. Every message used by the API must exist in both `lang/en.json` and `lang/ar.json`, and `cargo test` checks it.

Language is chosen by the `x-locale` header (`en` or `ar`), then `Accept-Language`, then English. Field names go under `attributes` in both files, for example `"title": "العنوان"`. Read `features/translations/README.md` in the project before adding a new field.

## Checking input yourself

Sometimes a rule depends on other data. Add an error after validation with the framework's error helpers, or validate a value outside a request. The framework guide `validation.md` shows both; keep the logic small and explicit.

## Try it

1. Create `StoreComment { #[validate(required, max_length(500))] body: String }` with `#[validate(anyone)]`.
2. Write a handler that stores it and returns a redirect.
3. Send an empty body with `curl -X POST … -H 'content-type: application/json' -d '{}'` and read the `422`.
4. Add an Arabic message for the new field in `lang/ar.json` and send `x-locale: ar`.

## Checkpoint

1. Why must every input struct declare `anyone`, `authenticated`, or an `authorize` function?
2. What is the difference between a create request and an update request with `Sometimes<T>`?
3. Why does a `u32` field not need a rule that checks for negative numbers?

---

# Chapter 14: Models, Migrations and Queries

## You will learn

- How a `#[model]` struct maps to a table, and how migrations create that table.
- How to read, create, update and delete rows with typed queries.
- How factories create test data, and how relationships are declared.

## Migrations: the schema under version control

Schema changes live in `database/migrations/` as Rust files. Each file has one `migrate` function that runs once per database. The project's example table, `database/migrations/2026_12_02_000000_create_examples_table.rs`, reads like this:

```rust,laravel
use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("examples", |table| {
            table.id();
            table.string("title").unique();
            table.string("slug").index();
            table.text("description").nullable();
            table.boolean("publish").default(false);
            table.timestamps();
        })
        .await
}
```

Key facts:

- The file name starts with a UTC timestamp, so migrations run in the order you made them. Generate new ones with `laravel make:migration create_categories_table`.
- Migrations are **forward-only**. There is no `down`. To undo a change, write a new migration. Dropping a column in production can destroy data.
- The schema builder writes the right SQL for each database.
- Run them with `laravel migrate`. Each run records what it did in a `migrations` table.
- Put each table change in its own file on MySQL, because MySQL commits DDL statements implicitly.

## Models

A model is a struct annotated with `#[model]`. Each field is a column:

```rust,laravel
use laravel::model::{model, HasMany};
use laravel::time::Timestamp;

#[model]
pub struct Example {
    pub id: i64,
    pub title: String,
    pub slug: String,
    pub description: Option<String>,
    #[default]
    pub publish: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub translations: HasMany<ExampleTranslation>,
}
```

Rules from the framework's `models.md`:

- The table name is the struct name in snake case, made plural: `Example` becomes `examples`, `Category` becomes `categories`. Override with `#[model(table = "...")]`.
- `Option<T>` means a nullable column.
- `#[default]` marks a column with a database default, so you may omit it when creating and receive the stored value back.
- `#[has_many]` and `#[belongs_to]` declare relationships. Those fields are not columns.
- The primary key is `id` by default. An `i64` key is assigned by the database.
- `#[model]` derives `Clone`, `Debug` and `Serialize`, and generates `query`, `find`, `create`, `update` and `delete`. Do not name a field with one of those words.

A model file can also hold its factory and its policy, in the same file. The project's `src/models/example.rs` shows the full pattern.

## Reading rows

```rust,laravel
use laravel::prelude::*;

use crate::models::Post;

pub async fn index() -> laravel::Result<Json<Vec<Post>>> {
    let posts = Post::query()
        .filter(Post::votes.gt(100) & Post::published_at.is_not_null())
        .order_by(Post::published_at.desc())
        .get()
        .await?;

    Ok(Json(posts))
}
```

Typed columns such as `Post::votes` carry their Rust type, so comparing them with a string fails at compile time instead of at runtime. Combine conditions with `&` (and) and `|` (or).

Common readers:

| Call | Returns |
| --- | --- |
| `Post::find(id)` | `Option<Post>` |
| `.get()` | every matching row, as `Vec` |
| `.count()` | how many rows match |
| `.paginate(n)` | one page of rows, with the page number read from `?page=` |

Always pair pagination with a deterministic `ORDER BY`, ending with `id` as a tie-breaker, so pages never repeat or skip rows.

## Writing rows

Create with `create!`, usually from a validated fill struct (Chapter 13):

```rust,laravel
use laravel::model::create;

let post = create!(Post { ..input }).await?;
```

Update with `update!`. For a `PATCH` that sends only some fields, use the fields you got:

```rust,laravel
use laravel::model::update;

update!(user { ..input }).await?;
```

To delete, use the model's `delete` operation. The framework's `models.md` ("Deleting models") shows the exact call; check it there rather than guessing.

## The query builder

Models are built on the query builder, which also works on any table without a model:

```rust,laravel
use laravel::db::{self, col};

let active: u64 = db::table("users")
    .filter(col("active").eq(true))
    .count()
    .await?;
```

To process thousands of rows without loading them all, use `chunk_by_id`. It returns pages of rows ordered by an integer key, so the loop can update rows while it reads them.

## Factories: test data

A factory creates realistic rows for tests and seeding. From `src/models/example.rs`:

```rust,laravel
#[factory(Example)]
pub struct ExampleFactory;

impl ExampleFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Example> {
        let title = fake.sentence();

        create!(Example {
            slug: title.slug(),
            title,
            description: fake.paragraph(),
            publish: true,
        })
    }

    pub fn draft(self) -> Self {
        self.state(|example, _| example.publish(false))
    }
}
```

Then a test can say `Example::factory().draft().create().await?`. Chapter 17 uses factories in tests.

## Relationships in brief

`#[belongs_to]` on the child and `#[has_many]` on the parent connect rows. Load them on demand rather than always. The framework's `model-relationships.md` explains eager loading, `with_count` and how to avoid N+1 queries. An N+1 query, one query per item in a list, is the most common performance mistake.

## Try it

1. Write a migration that creates a `categories` table with `name` (unique), `slug`, and timestamps. Use `laravel make:migration create_categories_table` to start.
2. Create the matching `Category` model with `#[model]`.
3. Write a function that returns every published category, ordered by name.

## Checkpoint

1. Why are migrations forward-only in Laravel for Rust?
2. What does `#[default]` change about `create!`?
3. Why should every paginated query end its `ORDER BY` with `id`?

---

# Chapter 15: Responses, Authentication and Permissions

## You will learn

- The response types you return from handlers: `Json`, `Created`, `NoContent`, redirects and Inertia pages.
- How the admin API authenticates with bearer tokens, and checks admin users and permissions.
- Which parts of this protection are real, and which are not yet audited.

## Responses

A handler returns anything that implements `IntoResponse`. The common ones:

```rust,laravel
use laravel::http::{Created, NoContent};
use laravel::prelude::*;

// 200 with JSON
pub async fn show(example: Example) -> Json<ExampleResource> { /* … */ todo!() }

// 201 with JSON
pub async fn store() -> Created<ExampleResource> { todo!() }

// 204, no body
pub async fn destroy() -> NoContent { NoContent }
```

| Return | Status | Use for |
| --- | --- | --- |
| `Json<T>` | 200 | Any `Serialize` value |
| `Created` | 201 | After creating a resource |
| `NoContent` | 204 | After deleting |
| `redirect!(…)` | 302 | After a form submission |
| `inertia::render(…)` | 200 | A React, Vue or Svelte page with its props |
| `Html::raw(…)` | 200 | HTML you trust |

Fields marked `#[serde(skip)]` never reach JSON. The `User` model uses this for its password.

In this project, API responses never return a bare `Json<T>`. They go through `api_base::ok`, `created` or `paginated`, which wrap the data in the `{ success, message, data }` envelope. That is a project rule, not a framework rule, and it keeps every client's parser simple.

## Who is calling?

Two kinds of routes exist:

- `web` routes use a **session** and cookies. Forms and Inertia pages use these. `Authenticated<User>` redirects guests to the login page.
- `api` routes are **stateless**. Clients send a token in a header.

The admin API in this project is an `api` route. Its auth design is documented in `features/auth/README.md`:

1. A user logs in with `POST /api/admin/auth/login` (email and password). The password is checked against a hash.
2. The server creates a random **access token**, stores only its SHA-256 **hash** in the `personal_access_tokens` table, and returns the token once.
3. Every later request sends `Authorization: Bearer <token>`. A **request guard** hashes the header value and looks it up.
4. A **refresh token** is rotated on each use. Reuse of an old refresh token revokes the family.

Storing only the hash means a leaked database does not leak live tokens. This is the pattern the framework's `authentication.md` recommends.

## The route protection

From `src/routes/api.rs`, the admin group is layered:

```rust,laravel
resource!(examples)
    .middleware_for([Action::Index, Action::Show], can(Ability::Show))
    .middleware_for([Action::Store], can(Ability::Create))
    .middleware_for([Action::Update], can(Ability::Update))
    .middleware_for([Action::Destroy], can(Ability::Delete));
```

Each request then passes these checks in order:

1. `ensure_admin_api_enabled`: a kill switch that closes the whole admin API when `ADMIN_API_ENABLED` is false.
2. `Authenticate::via::<AdminTokens>()`: a valid bearer token, otherwise `401`.
3. `ensure_admin_user`: the user must be an active admin, otherwise `403`.
4. `ensure_permission(...)`: the user must hold the permission for this action, otherwise `403`.

Permissions come from a `PermissionSection` enum (for example `Example`) and an `Ability` (`Show`, `Create`, `Update`, `Delete`). A role grants `MANAGE_EXAMPLE` (all abilities for the section) or one specific `PERMISSION_CREATE_EXAMPLE`. The `SUPER_ADMIN` role grants everything.

## Creating the first admin

The project never stores a password. Create the first admin from the command line:

```bash
laravel migrate
laravel admin:create --email you@example.com --name "Your Name"
```

The command creates the user and gives them the `SUPER_ADMIN` role. Follow its prompts for the password, which it never stores in the repository. The project's `laravel install` command does the same steps in a guided way.

Then log in:

```bash
curl -s -X POST http://127.0.0.1:8000/api/admin/auth/login \
  -H 'content-type: application/json' \
  -d '{"email":"you@example.com","password":"<your password>"}'
```

Set `ADMIN_API_ENABLED=true` in your `.env` first. It is `false` by default.

## Testing as a user

Tests skip the guard by acting as a user directly:

```rust,laravel
app.get("/api/admin/examples")
    .acting_as(&app::testing::super_admin().await?)
    .await
    .assert_ok();
```

This is the form the project's `AGENTS.md` prescribes.

Chapter 17 covers this. Always write one `403` test per permission, so that a missing check fails a test.

## What is not finished

The project's `features/auth/README.md` says plainly that this auth is **real but not audited**. Before a public launch you still need:

- a security review of the login, reset and token flows;
- rate limits tuned for your traffic (the README lists them under "Limits");
- secret management for `APP_KEY` and mail credentials;
- a plan for lost 2FA devices and recovery codes.

Calling your app "secure" because it uses tokens and hashes would be an overstatement. Security is a process.

## Try it

1. Read `src/http/middleware/admin_api.rs`. Find where `403` is returned for a missing permission.
2. Create an admin with `laravel admin:create`, log in with `curl`, and call `GET /api/admin/examples` with the token.
3. Call the same URL without the header and note the status code.

## Checkpoint

1. Why does the server store a hash of the access token rather than the token itself?
2. What is the difference between `401` and `403` in the admin API?
3. Why does the kill switch not replace the token and permission checks?

---

# Chapter 16: Queues, Jobs and Events

## You will learn

- Why some work should happen after the response is sent, in a **queue**.
- How to write a job with `#[derive(Queueable)]` and `#[job]`, and dispatch it.
- How to run the worker, and how to test that a job was queued.

## Why queues

A user should not wait while your server sends fifty emails or processes an uploaded video. A **queue** stores that work as a *job*. The request finishes immediately, and a separate **worker** process runs the job in the background.

Use a queue for slow work, work that talks to other services, and work that can be retried. Use the framework's `task::background` only for small work that may be lost if the process restarts.

## Writing a job

From the framework's `queues.md`, a job is a struct plus an impl:

```rust,laravel
// src/jobs/process_podcast.rs
use laravel::queue::{Queueable, job};

use crate::models::Podcast;

#[derive(Queueable)]
pub struct ProcessPodcast {
    pub podcast_id: i64,
}

#[job]
impl ProcessPodcast {
    async fn handle(self) -> laravel::Result<()> {
        let podcast = Podcast::find_or_fail(self.podcast_id).await?;

        // process the podcast…

        Ok(())
    }
}
```

Three rules:

1. Jobs are **serialised** before they wait in the queue. Store plain data (IDs, strings, numbers), not open connections or file handles.
2. `handle` consumes `self`. It may also take services with `Inject<T>` and config with `Section<T>`.
3. A job can store a **model** directly. Laravel stores only its key and reloads a fresh copy when the job runs. If the row was deleted meanwhile, the job is dropped without running.

Jobs are discovered automatically: put them in `src/jobs/` and there is nothing to register.

## Dispatching

Dispatch with `dispatch()` on the job value:

```rust,laravel
ProcessPodcast { podcast_id: podcast.id }.dispatch().await?;
```

Options chain before dispatch: the queue name, a delay, and the connection. The framework's `queues.md` lists them under "Connections, queues, and delays". Dispatch inside a database transaction carefully: a job may run before the transaction commits. The guide's "Database transactions" section explains the behaviour.

## Configuration

By default the `database` driver stores jobs in a `jobs` table. The default connection is set by `QUEUE_CONNECTION`. Redis and Amazon SQS are supported through their own variables.

The migration for the table comes from a framework macro, in a migration file:

```rust,laravel
laravel::queue::tables!();
```

## Running the worker

```bash
laravel queue:work
laravel queue:work --queue=high,default
```

`laravel dev` starts a worker alongside the server during development. In production you run workers as their own processes, and restart them after each deploy so they load the new code. The guide's "Running workers in production" section covers process managers.

## Failed jobs

A job that keeps failing is moved to the `failed_jobs` table, where you can inspect and retry it. Limit retries and set timeouts per job, so one bad job cannot block the queue.

## Events and listeners

An **event** announces that something happened, such as "a post was published". **Listeners** react to it. Keep events small and named after the past tense (`PostPublished`). Group related events and listeners in `src/events/` and `src/listeners/`; a listener can itself be queued so the request does not wait.

## Testing jobs

Test that the right job is dispatched, without running it. `queue::fake()` intercepts jobs:

```rust,laravel
use laravel::queue;
use laravel::testing::prelude::*;

#[laravel::test]
async fn uploading_a_podcast_queues_processing(app: Application) {
    let queue = queue::fake();

    app.post("/podcasts").json(json!({ "title": "Episode 1" })).await.assert_redirect();

    queue.assert_pushed::<ProcessPodcast>();
    queue.assert_pushed_times::<ProcessPodcast>(1);
}
```

Test the job's own logic separately: create a row with a factory, build the job, call `handle`, and assert the result. The framework's `queues.md` "Testing a job" section shows the pattern.

## Try it

1. Write a `SendWelcomeEmail { user_id: i64 }` job whose `handle` loads the user with `User::find_or_fail` and returns `Ok(())`.
2. Dispatch it from a handler after a successful signup.
3. Write a test that calls the signup endpoint and asserts `assert_pushed::<SendWelcomeEmail>()`.

## Checkpoint

1. Why should a job store an ID rather than a live database connection?
2. What happens to a queued model whose row was deleted before the worker ran?
3. What is the difference between a job and an event?

---

# Chapter 17: Testing Laravel for Rust Applications

## You will learn

- How a feature test sends real HTTP requests through your whole application.
- How to assert status codes, JSON content and the database.
- How to fake queues and mail, act as a user, and control time.

## Why feature tests

Unit tests check one function. **Feature tests** check a whole request: routing, middleware, validation, the handler, the action and the response. Laravel for Rust lets you send requests to your application in-process, without opening a network port, so tests are fast and realistic.

```rust,laravel
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_application_returns_a_successful_response(app: Application) {
    app.get("/").await.assert_ok();
}
```

`app.get("/")` runs the full middleware, routing and error pipeline. `assert_ok()` checks for `200`.

## Test layout

- Unit tests in the same file as the code, inside `#[cfg(test)]` (Chapter 9).
- Feature tests in `tests/`, one file per resource: `tests/examples.rs`, `tests/admin_auth.rs`.

The project's test helpers live in `src/testing.rs`. Your tests build the application with those helpers so they get the test configuration:

```rust,laravel
fn admin_app() -> Application {
    app::testing::configure().with_env("ADMIN_API_ENABLED", "true").create()
}
```

`with_env` overrides one variable for a single test application. Each test gets its own application and, with database refreshing enabled, its own database.

Run tests:

```bash
cargo test                  # everything
cargo test examples         # only tests whose names contain "examples"
```

## Making requests

Test requests look like application requests:

```rust,laravel
app.get("/api/examples").await;
app.get(format!("/api/examples/{}", id)).await;
app.post("/podcasts").json(json!({ "title": "Episode 1" })).await;
```

Set headers and send input in the same chain, and use `.acting_as(&user)` to skip the login step for a user:

```rust,laravel
app.get("/api/admin/examples")
    .acting_as(&app::testing::super_admin().await?)
    .await
    .assert_ok();
```

## Assertions

Chain assertions on the response:

```rust,laravel
app.get("/api/examples")
    .await
    .assert_ok()
    .assert_json(json!({
        "success": true,
        "statusCode": 200,
        "pagination": { "page": 1, "limit": 10, "pages": 1, "totalItems": 1 },
    }))
    .assert_json_path("pagination.items.0.title", "Visible")
    .assert_json_missing_path("pagination.items.0.publish");
```

Useful ones:

| Assertion | Checks |
| --- | --- |
| `assert_ok()`, `assert_not_found()` | The status code |
| `assert_redirect()` | A redirect happened |
| `assert_json(...)` | A subset of the JSON matches |
| `assert_json_path(path, value)` | One value at a path, such as `data.id` |
| `assert_json_missing_path(path)` | A field is absent, which proves it is hidden |

The `assert_json_missing_path` check is important. A published API must not leak fields such as `publish` or internal IDs, and a test is the only way to be sure.

## Factories and the database

Create data with factories (Chapter 14):

```rust,laravel
let draft = Example::factory().draft().create().await?;
let published = create!(Example::factory() { title: "Hello World", slug: "hello-world" }).await?;
```

Then assert on it:

```rust,laravel
app.get(format!("/api/examples/{}", draft.id)).await.assert_not_found();

app.get("/api/examples/slug/hello-world")
    .await
    .assert_ok()
    .assert_json_path("data.title", "Hello World");
```

The test above also shows the rule: **a draft must not be visible on the public website.** Test the rule, not just the happy path.

## Faking services

Replace side effects with fakes, so tests do not send real email or queue real jobs:

```rust,laravel
use laravel::queue;
use laravel::mail;

let queue = queue::fake();
let mail = mail::fake();
```

After the request, assert what happened: `queue.assert_pushed::<Job>()`, or check the mail the fake recorded. Chapter 16 showed the queue fake.

## Time

Never call the system clock directly. Use `laravel::now()` so tests can move time. The framework's `testing.md` "Time travel" section shows `app.travel(...)`. Test expiry (a token that is valid for one hour) by moving time, not by sleeping.

## Testing errors and validation

A `422` test checks that invalid input is rejected and the message is correct. Send bad input, then assert the status and the error keys:

```rust,laravel
app.post("/api/admin/examples")
    .acting_as(&app::testing::super_admin().await?)
    .json(json!({}))
    .await
    .assert_unprocessable();
```

The framework's `testing.md` lists `assert_status(code)` for any status and named helpers such as `assert_unprocessable()` for the common ones.

Always test the failure path of every endpoint you add. Most bugs live there.

## The quality gate

The project's `scripts/check.sh` runs what CI runs:

```bash
scripts/check.sh
```

It checks formatting (`cargo fmt`), lints with warnings as errors (`cargo clippy -- -D warnings`), runs the OpenAPI crate's tests, runs the app tests, and confirms `docs/openapi.json` is up to date. A change is not finished until it passes.

## Try it

1. Write a feature test for `GET /api/examples` that creates two published examples and one draft, then asserts `totalItems` is 2.
2. Write a test that a `POST` with an empty body returns `422`.
3. Run `scripts/check.sh` and read every step's output.

## Checkpoint

1. What does a feature test cover that a unit test does not?
2. Why assert that a field is missing, not only that the expected fields are present?
3. Why use `laravel::now()` instead of the system clock in code that tests will exercise?

---

# Chapter 18: Build a Resource, End to End

This chapter builds a real feature: **categories**, served publicly at `/api/categories` and managed by admins at `/api/admin/categories`. The project's own `docs/03-adding-a-resource.md` is the authoritative checklist. Follow it step by step. Each step below says which file to copy.

The `examples` resource already does everything. Your job is to copy it, rename it, and understand each part.

## Step 0: Plan the resource

Write down the fields before you type anything:

| Field | Type | Rules |
| --- | --- | --- |
| `id` | integer | assigned by the database |
| `name` | text | required, at most 255 characters, unique |
| `slug` | text | generated from the name |
| `publish` | boolean | defaults to `false` |
| `created_at`, `updated_at` | timestamps | automatic |

A plan saves hours. Most bugs in Laravel for Rust projects are a field that existed in one layer and not another.

## Step 1: Migration

```bash
laravel make:migration create_categories_table
```

Edit the generated file, copying the columns from the example migration:

```rust,laravel
use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("categories", |table| {
            table.id();
            table.string("name").unique();
            table.string("slug").index();
            table.boolean("publish").default(false);
            table.timestamps();
        })
        .await
}
```

Then run `laravel migrate`.

## Step 2: Model and factory

Copy `src/models/example.rs` to `src/models/category.rs`. Rename `Example` to `Category`, set the fields to match the table, and keep the factory. Then export it from `src/models/mod.rs`:

```rust,laravel
mod category;
pub use category::{Category, CategoryFactory};
```

Keep the model, its scopes, its policy and its factory in one file. Chapter 14 shows the pattern.

## Step 3: Filter

The filter struct turns `?search=…&sort=…&limit=…` into a database query. Copy `src/http/query_filter/example_filter.rs` to `category_filter.rs` and change:

- the filterable fields (for example `search`);
- the allow-listed sort columns (`id`, `name`, `created_at`), since anything else is dropped;
- the `apply` method, which adds the conditions and always ends with `id` as the tie-breaker;
- a `CATALOG` listing every filter. The catalog feeds the OpenAPI document and the `options` endpoint, so keep it accurate.

Add the catalog to `catalogs()` in `src/http/query_filter/catalog.rs`. The project's test `documented_sort_columns_match_the_filter` fails if they disagree.

## Step 4: Requests

Copy `src/http/requests/admin/example_request.rs` to `category_request.rs`:

- `StoreCategoryRequest`: required fields as plain types, optional fields as `Option<T>`.
- `UpdateCategoryRequest`: every field as `Sometimes<T>`, so a missing field keeps its value.
- `unique` on update uses `ignore = route("category")`, so a category is not "taken" by itself.
- Every rule has a translation key as its message.

Add the field names under `attributes` in **both** `lang/en.json` and `lang/ar.json`. Export the types from `src/http/requests/admin/mod.rs`.

## Step 5: Resources

A resource decides which fields reach the client. Copy the two example resources:

- `src/http/resources/example_resource.rs` to the admin `category_resource.rs`;
- `src/http/resources/website/example_resource.rs` to the website version.

Fields that appear only in the details view are `Option` values, filled when the group is `Details`. The website version shows only published categories, in the request's language.

## Step 6: Actions

Copy `src/actions/examples.rs` to `src/actions/categories.rs`, keep only the functions you need, and declare `pub mod categories;` in `src/actions/mod.rs`.

An action is a plain async function. It is where the work happens, so it can be tested without HTTP:

```rust,laravel
pub async fn create(input: StoreCategoryRequest) -> laravel::Result<Category> {
    create!(Category { ..input }).await
}
```

## Step 7: Handlers

Handlers are thin. Copy `src/http/handlers/api/examples.rs` to `api/categories.rs` for the website, and `api/admin/examples.rs` to `api/admin/categories.rs` for admins. Declare both in their `mod.rs` files.

A handler reads input, calls one action, and returns the envelope:

```rust,laravel
pub async fn store(Valid(input): Valid<StoreCategoryRequest>) -> laravel::Result<Created<CategoryResource>> {
    let category = actions::categories::create(input).await?;

    Ok(api_base::created(CategoryResource::make(&category, SerializedGroup::Details)))
}
```

Check the shape: `api_base::created` returns `201` with `{ success, message, data }`. The project's rule is that every API response goes through a resource and an envelope.

## Step 8: Permissions

Add a variant to `PermissionSection` in `src/constant/permission_type.rs`, and to `PermissionSection::ALL`:

```rust,laravel
pub enum PermissionSection {
    Example,
    Category,
}
```

Now an admin needs `MANAGE_CATEGORY`, or `PERMISSION_SHOW_CATEGORY` for reading, and so on. `SUPER_ADMIN` has everything automatically.

## Step 9: Routes

In `src/routes/api.rs`, add the public routes inside `website`, and the admin routes inside `admin::routes` with a permission on each action:

```rust,laravel
// website
{
    use crate::http::handlers::api::categories;
    resource!(categories::{index, show});
}

// admin, inside the signed-in group
{
    use crate::http::handlers::api::admin::categories;
    resource!(categories)
        .middleware_for([Action::Index, Action::Show], can(Ability::Show))
        .middleware_for([Action::Store], can(Ability::Create))
        .middleware_for([Action::Update], can(Ability::Update))
        .middleware_for([Action::Destroy], can(Ability::Delete));
}
```

Import the module as `categories` in a small block. Never write `resource!(admin::categories)`. The framework would treat `admin` as a parent resource.

Run `laravel route:list` and confirm each route appears with its middleware.

## Step 10: Documentation

The OpenAPI document is **generated** from code. Never edit `docs/openapi.json` by hand. The steps:

1. Copy `src/http/docs/schemas/example.rs` to `category.rs` and describe the JSON and request fields.
2. Copy `src/http/handlers/api/openapi/examples.rs` to `categories.rs` and declare the resource and its operations, using the catalog for query parameters.
3. Register the module in `src/http/handlers/api/openapi/mod.rs`, in `modules()`. Without this line, the operations do not appear.
4. Run `laravel openapi:generate`.

The framework has no per-route annotations. A single declaration produces every operation with its parameters and error statuses.

## Step 11: Tests

Copy `tests/examples.rs` to `tests/categories.rs` and write at least:

- a public list test (published only);
- a draft test (`404` on the website);
- a create test with a `201`;
- a `422` test for invalid input;
- a `403` test per permission, for a user who lacks it.

```rust,laravel
#[laravel::test]
async fn a_user_without_permission_cannot_create_a_category(app: Application) -> laravel::Result<()> {
    app.post("/api/admin/categories")
        .acting_as(&app::testing::admin_with(&[]).await?)
        .json(json!({ "name": "Books" }))
        .await
        .assert_forbidden();

    Ok(())
}
```

`admin_with` takes a list of permission names, such as `"PERMISSION_SHOW_CATEGORY"`, and creates an active admin holding exactly those. An empty list gives an admin with no permissions. The repository's `tests/admin_auth.rs` uses it this way.

## Step 12: The gate

```bash
scripts/check.sh
```

Everything must pass. If `check.sh` is green, the resource is consistent across routes, validation, permissions, documentation and tests.

## The checklist

Use the project's checklist from `docs/03-adding-a-resource.md`. Tick each line:

- migration, `laravel migrate`
- model and factory, exported
- filter and `CATALOG`, added to `catalogs()`
- store and update requests, exported, with translations
- admin and website resources, exported
- actions module, declared
- website and admin handlers, declared
- `PermissionSection` variant
- admin routes with per-action permissions
- docs schemas, module, `modules()` entry, `laravel openapi:generate`
- language files: `attributes` in both `en` and `ar`
- feature tests, including `403` cases
- `scripts/check.sh` green

## Try it

Do the whole checklist for a `Tag` resource with one field, `name`. It is small on purpose: the aim is to see every layer once.

## Checkpoint

1. In which order do the layers run for a `POST /api/admin/categories` request?
2. Why does the action take the validated input rather than the raw request?
3. Why must the OpenAPI document be generated, not edited by hand?

---

# Chapter 19: From Project to Production

## You will learn

- How to check that your code, documentation and tests agree before release.
- How to build for production and what must be configured on the server.
- What to review before you put a real user's data into the system.

## The release gate

Before anything ships, run the same checks CI runs:

```bash
scripts/check.sh
```

The script runs, in order:

1. `cargo fmt --check`: formatting is consistent.
2. `cargo clippy -- -D warnings`: the linter's warnings are errors.
3. The OpenAPI crate's own tests.
4. `cargo test`: the application's feature tests, including the documentation tests that compare the OpenAPI document with the real routes.
5. `laravel openapi:generate --check`: the committed `docs/openapi.json` is exactly what the code generates.

If step 5 fails, do not hand-edit the JSON. Run `laravel openapi:generate`, then review the diff, because the diff is the change your API consumers will see.

## Production settings

Before deploying, check that:

- `APP_ENV` is `production`;
- `APP_DEBUG` is `false`;
- `APP_KEY` is set and kept secret (it encrypts cookies and sessions; rotating it needs the framework's key-rotation steps);
- `ADMIN_API_ENABLED` is `true` only where the admin API should be reachable;
- the database is the same engine you developed against (PostgreSQL, MySQL or SQLite), with a backup plan.

Secrets live in the server's environment or a secret store, not in Git. The `.env` file is for local development.

## Build and run

The framework's `installation.md` gives the production steps:

```bash
npm run build
cargo run --release
```

Build the frontend assets first, stop the Vite development server, and run the release binary. If you use Inertia server-side rendering, build with `npm run build:ssr` and run the SSR process beside the application.

`laravel` commands can run on the server too. Run migrations as a deliberate step, not as a side effect of starting the app:

```bash
laravel migrate
```

Migrations are forward-only, so take a database backup before each one that changes existing data.

## Workers

Queue workers are separate processes:

```bash
laravel queue:work
```

Run them under a process manager such as systemd or Supervisor. Restart them after every deploy so they load the new code. A job that is stuck or failing should be visible in `failed_jobs`, not silently lost.

## Health checks

The project exposes a health route at `/up`, configured in `src/app.rs`. Point your load balancer or uptime monitor at it. The framework's `features/health` README in the project describes what it checks.

## Logging and errors

Errors on `/api/*` become the JSON envelope. Do not return internal error details to clients: log them on the server with `tracing`, and return a short message. The framework's `logging.md` and `tracing.md` guides explain levels and output.

## Security review

The project's own documentation says its auth is **real but not audited**. Before you launch with real users, work through this list:

| Area | Question to answer |
| --- | --- |
| Login | Are failed attempts throttled per account and per IP? (`features/auth/README.md`, "Limits") |
| Tokens | Are access and refresh tokens long-lived? Who can revoke them? |
| Passwords | Is the reset link single-use and short-lived? |
| 2FA | What happens when a user loses the device? Are recovery codes stored hashed? |
| Permissions | Does every admin action have a test that a user without the permission gets `403`? |
| Input | Does every request struct declare who may submit it, and are sort columns allow-listed? |
| Data | Are personal fields hidden from API responses (`assert_json_missing_path`)? |
| Dependencies | Do you run `cargo audit` or an equivalent before each release? |

Have someone other than the author review the answers. Security depends on process as much as code.

## Release notes

Publish user-visible changes only. Explain what the user can now do or what no longer works. Keep internals, refactors and incident details out of public notes, and put them in the team's own log.

## Monitoring

After release, watch three things: error rate, latency of the slowest endpoints, and the length of the job queue. A rising queue usually means a stuck or slow worker. The framework's `tracing.md` shows how to export traces.

## Try it

1. Run `scripts/check.sh` on your category resource from Chapter 18. Fix anything it reports.
2. Write your own list of five things to verify before your first real user signs up.
3. Set `APP_DEBUG=false` locally and check that an error response no longer shows internal details.

## Checkpoint

1. What is the difference between `cargo test` and `scripts/check.sh`?
2. Why should you back up the database before running a forward-only migration?
3. Why is "the code is tested" not the same as "the system is secure"?

---

# Appendix A: Cheat Sheet, Glossary and Checkpoint Answers

## Rust cheat sheet

```rust,snippet
let x = 5;                    // immutable
let mut y = 0;                // mutable
const MAX: u32 = 100;         // compile-time constant
let t: (i32, &str) = (1, "a");
let a: [i32; 3] = [1, 2, 3];

fn add(a: i32, b: i32) -> i32 { a + b }      // last expression is returned

let s2 = s1;                  // move (s1 is no longer valid for String)
let s3 = s1.clone();          // deep copy
fn read(s: &String) {}        // shared borrow: many allowed
fn write(s: &mut String) {}   // exclusive borrow: one at a time

struct P { x: i32 }          // #[derive(Debug)] to print with {:?}
impl P { fn new() -> Self { Self { x: 0 } } fn get(&self) -> i32 { self.x } }

enum Shape { Circle(f64), Dot }
match shape { Shape::Circle(r) => r, Shape::Dot => 0.0 }   // must be exhaustive
if let Some(v) = maybe { }

fn parse(s: &str) -> Result<i32, ParseIntError> { let n = s.parse::<i32>()?; Ok(n) }
let v: Option<i32> = None; v.unwrap_or(0);

let v: Vec<i32> = vec![1, 2, 3];
let total: i32 = v.iter().filter(|x| **x > 1).map(|x| x * 2).sum();
let m: HashMap<String, u32> = HashMap::new();
*m.entry(key).or_insert(0) += 1;

trait Greet { fn hi(&self) -> String; }
fn show<T: Display>(t: T) {}  fn show2(t: &impl Greet) {}
let items: Vec<Box<dyn Greet>> = vec![];

let f = |x: i32| x + 1;       let g = move || println!("{name}");

std::thread::spawn(move || { });   // join with handle.join()
Arc::new(Mutex::new(0));           // shared mutable across threads

#[cfg(test)] mod tests { #[test] fn works() { assert_eq!(1 + 1, 2); } }
```

## Laravel for Rust cheat sheet

```bash
laravel new app --rust        # create a project
laravel dev                   # server + worker + frontend
laravel route:list -v         # routes with middleware
laravel make:migration create_things_table
laravel migrate
laravel admin:create --email you@example.com --name "Name"
laravel queue:work
laravel openapi:generate      # never edit docs/openapi.json by hand
scripts/check.sh              # the release gate
cargo test things             # tests whose name matches
```

```rust,laravel
route.get("/things/{thing}", things::show);      // model binding by URI segment
resource!(things::{index, show});                // selected actions only
route!(things::show, &thing)?;                   // link by handler

#[laravel::input(fills = Thing)]
#[validate(anyone)]
pub struct StoreThing { #[validate(required, max_length(255))] name: String }

pub async fn store(Valid(input): Valid<StoreThing>) -> laravel::Result<Created<ThingResource>>

let rows = Thing::query().filter(Thing::publish.eq(true)).get().await?;
create!(Thing { ..input }).await?;
update!(thing { ..input }).await?;

#[laravel::test]
async fn name(app: Application) -> laravel::Result<()> {
    app.get("/api/things").await.assert_ok();
    Ok(())
}
```

## Glossary

| English | Meaning |
| --- | --- |
| Borrow (`&`, `&mut`) | A temporary reference to a value owned by someone else |
| Cargo | Rust's build tool and package manager |
| Closure | An unnamed function that can capture variables |
| Crate | A unit of Rust compilation: a binary or a library |
| Drop | Freeing a value when its owner goes out of scope |
| Enum | A type that is one of several variants, each may hold data |
| Extractor | A handler argument that Laravel builds from the request |
| Factory | Code that creates realistic test rows |
| Feature test | A test that sends a real request through the whole application |
| Fill struct | An input struct that saves directly into a model |
| Generic | A type or function parameterised over other types |
| Iterator | A lazy sequence of values, processed step by step |
| Lifetime | The span of code in which a reference is valid |
| Migration | A versioned, forward-only change to the database schema |
| Move | Transferring ownership of a value to another binding |
| Option | A value that may be `Some` or `None` |
| Ownership | The rule that every value has one owner, which frees it |
| Queue | A list of background jobs waiting for a worker |
| Result | A value that is `Ok` on success or `Err` on failure |
| Slice | A borrowed view of part of a collection, such as `&str` |
| Trait | A set of methods a type can implement, like an interface |
| Validation | Checking input against rules before the handler runs |

## Answers to the checkpoints

**Chapter 1.** 1. `cargo run` builds the project with its settings and dependencies, then runs it; `rustc` only compiles one file. 2. `{}` uses the Display form for readable text; `{:?}` uses the Debug form, which shows structure. 3. `main` is the entry point the operating system calls.

**Chapter 2.** 1. It prevents accidental changes, which are a common source of bugs. 2. Shadowing creates a new variable and can change its type; `mut` changes the value of the same variable. 3. The function returns `()` and the compiler reports a type mismatch.

**Chapter 3.** 1. Each value has one owner; the owner's scope end drops it; ownership can move. 2. Integers are `Copy`, so assigning them copies the bits. `String` owns heap memory, so assigning it moves ownership. 3. Allowing both would let a reader see data change underneath it, which causes bugs and data races.

**Chapter 4.** 1. A method takes `self`; an associated function does not and is called with `::`. 2. So that every case is handled and a new variant cannot be forgotten. 3. When you only care about one variant and want less code.

**Chapter 5.** 1. `null` can be used by mistake; `Option` forces the program to handle absence. 2. It returns the `Err` from the current function. 3. In tests, examples, or when a failure is a bug you cannot recover from; not in request handling.

**Chapter 6.** 1. `get` gives you a choice; `[]` assumes the index exists. 2. `String` is owned and growable; `&str` is borrowed. Function parameters should usually be `&str`. 3. It finds the entry for `word`, inserts `0` if missing, and adds one to its count.

**Chapter 7.** 1. A trait describes behaviour; a generic is a placeholder for a type. 2. It tells the compiler that `T` can be printed with `{}`. 3. When you need different types in one collection, at a small runtime cost.

**Chapter 8.** 1. Nothing runs until a consumer asks for the values. 2. Adapters return new iterators; consumers produce a final value. 3. Because `filter` receives a reference to each item, so you need one or two dereferences to compare it.

**Chapter 9.** 1. The compiler cannot tell which input the result borrows from, and `'a` states that the result lives no longer than the inputs. 2. When several owners share a value on one thread; `Box` has a single owner. 3. `pub` makes an item visible outside its module; private items are hidden.

**Chapter 10.** 1. Without `move`, the thread could outlive the borrowed variable. 2. `Arc` uses atomic counting and is safe across threads; `Rc` is not. 3. Blocking stops every other task on that thread from running.

**Chapter 11.** 1. Axum and Tokio. 2. A handler handles the HTTP exchange; an action does the domain work. 3. The framework's bundled Markdown guides for the exact version.

**Chapter 12.** 1. It returns a `404` and the handler never runs. 2. Because it reads the body, and a body can be read once. 3. If the URI changes, the compiler finds the broken links; string URLs fail silently.

**Chapter 13.** 1. So that every request has a clear rule about who may submit it. 2. A create request needs its required fields; an update request uses `Sometimes<T>` so missing fields keep their values. 3. Its type already rejects negative numbers.

**Chapter 14.** 1. So the history of the schema is never rewritten and no data is lost by an undo. 2. A field marked `#[default]` may be omitted and receives the database default. 3. Without it, pages can overlap or skip rows when values tie.

**Chapter 15.** 1. So a leaked database does not expose working tokens. 2. `401` means not authenticated (no valid token); `403` means authenticated but not allowed. 3. It is a switch to close the whole API, not a check on who the caller is.

**Chapter 16.** 1. Jobs are serialised and run in another process, so live connections cannot travel with them. 2. The worker drops the job without running it. 3. A job is work to be done by a worker; an event is a notice that something happened, which listeners may react to.

**Chapter 17.** 1. It runs the whole request pipeline, including routing, middleware and error handling. 2. A field that should be hidden is a security issue if it leaks. 3. So tests can control time and check expiry without waiting.

**Chapter 18.** 1. Route and middleware, then extraction and validation, then the handler, then the action, then the resource and envelope. 2. So the action depends only on validated, typed data and can be tested without HTTP. 3. Hand edits drift from the code; the generator keeps them in step and the tests check it.

**Chapter 19.** 1. `cargo test` runs the application's tests; `scripts/check.sh` runs formatting, linting, tests and the documentation check. 2. Migrations are forward-only, so a backup is the only way back from a bad change on live data. 3. Tests show the behaviour you expected; security also depends on threat review, configuration and process.

---

# Appendix B: Working on This Project

This appendix is a field guide to the **laravel-rust-base** project. Read it once before your first change, then keep it open while you work. It covers the structure, the daily workflow, and a step-by-step way to add a feature, with a worked example you can run.

## 1. The big picture

The project is a Laravel for Rust application with an Inertia and React frontend. Its backend follows one pattern, borrowed from the AromaCare PHP project:

```text
request → route → middleware → handler → action → model
                                          ↓
                       request struct (input) · filter (lists)
                       resource (JSON out) · docs (OpenAPI) · tests
```

Each layer has one job:

| Layer | Folder | Job |
| --- | --- | --- |
| Route | `src/routes/api.rs` | Maps a URL and method to a handler. Lists URIs, nothing else. |
| Middleware | `src/http/middleware/` | Checks things before the handler: kill switch, login token, admin, permission. |
| Request | `src/http/requests/admin/` | Describes and validates the input. |
| Handler | `src/http/handlers/api/` | Reads typed input, calls one action, returns the response. Stays short. |
| Action | `src/actions/` | The real work: queries, rules, side effects. Plain async functions. |
| Model | `src/models/` | A table as a Rust struct, with its factory in the same file. |
| Filter | `src/http/query_filter/` | Turns `?search=&sort=&limit=` into a safe database query. |
| Resource | `src/http/resources/` | Decides which fields leave the API, and in which shape. |
| Envelope | `src/http/api_base/` | Wraps every response as `{ success, message, data }`. |
| Docs | `src/http/handlers/api/openapi/` and `src/http/docs/` | Describes the API for OpenAPI. The JSON is generated, never hand-written. |
| Tests | `tests/` | Sends real requests through the whole stack. |

The rule that holds it together: **handlers stay thin, actions do the work, and the generated documentation and tests check that the layers agree.**

## 2. Where everything lives

```text
laravel-rust-base/
├── src/
│   ├── app.rs                 configuration: routes, middleware, errors, migrations
│   ├── lib.rs                 declares every module (a file not declared here is ignored!)
│   ├── routes/                api.rs (the /api routes), web.rs, channels.rs
│   ├── http/
│   │   ├── handlers/api/      website and admin handlers, plus openapi/ (docs modules)
│   │   ├── requests/admin/    store and update input structs
│   │   ├── resources/         JSON shapes (admin and website/)
│   │   ├── query_filter/      filters, sorting, catalog.rs (list of all filters)
│   │   ├── middleware/        admin_api.rs (permission checks), locale.rs
│   │   ├── api_base/          the response envelope
│   │   └── docs/              OpenAPI schemas and shared parameters
│   ├── actions/               domain work, one file per resource
│   ├── models/                one file per model: model, factory, policy
│   ├── constant/              permission sections, roles, serialized groups
│   ├── exceptions/            error envelope
│   ├── i18n/                  languages
│   ├── console/               artisan-style commands (admin:create, install, openapi:generate)
│   └── config/                configuration structs
├── database/migrations/       forward-only schema changes
├── lang/en.json, ar.json      every API message, in both languages
├── features/                  one README per feature: what it does, how to remove it
├── docs/                      the project's own guides (read 03-adding-a-resource.md)
├── crates/api_openapi/        a small private library that builds the OpenAPI document
├── tests/                     feature tests (examples.rs, admin_auth.rs, docs.rs, ...)
└── scripts/check.sh           the release gate: formatting, linting, tests, docs check
```

Two folders deserve special attention:

- **`features/`** explains each optional area. If you want to know how auth works, read `features/auth/README.md` before the code.
- **`docs/03-adding-a-resource.md`** is the official checklist for every new resource. This appendix summarises it; the original is the source of truth.

## 3. The framework docs

Laravel for Rust ships its own documentation, matching the exact version the project uses (0.1.4). Find it with:

```bash
cargo metadata --format-version 1 --offline \
  | python3 -c "import json,sys; [print(p['manifest_path'].rsplit('/',1)[0]+'/docs') for p in json.load(sys.stdin)['packages'] if p['name']=='laravel-rust']"
```

Open `documentation.md` in that folder for the table of contents. Look up an API there before you use it. Never guess a framework API from PHP Laravel or from another Rust framework.

## 4. Daily workflow

Follow this loop for every change:

1. **Pull the latest code** and check the branch: `git status` and `git pull`.
2. **Start the app**: `laravel dev`. It runs the server, the queue worker and the frontend. Open `http://127.0.0.1:8000`.
3. **Read before you write**: find a similar file (for example `examples`) and copy its pattern.
4. **Change one thing at a time.** Small steps make errors easy to find.
5. **Run the fast checks** while you work: `cargo test <name>` runs only the tests whose name matches.
6. **Run the gate** before you finish: `scripts/check.sh`. It must end with `All checks passed.`
7. **Regenerate docs** when you change an API: `laravel openapi:generate`, then review the diff in `docs/openapi.json`.
8. **Ask before committing or pushing.** Commit and push only when the owner asks.

### The commands you will use

Commands in this book follow the colour legend from the introduction: the command name is teal, the action word has its own colour, and names you choose are orange.

```bash
laravel new my-app --rust         # create a project
laravel dev                       # run server, worker and frontend
laravel route:list -v             # list routes with their middleware
laravel make:migration create_tags_table
laravel migrate                   # apply new migrations
laravel openapi:generate          # rebuild docs/openapi.json
laravel admin:create --email you@example.com --name "Your Name"
cargo test tags                   # run tests whose name contains "tags"
cargo fmt                         # format Rust code
cargo clippy --all-targets        # lint Rust code
scripts/check.sh                  # the full gate
```

## 5. How to create a new feature

Use this order every time. It works for a new resource, a new field, or a new endpoint.

| Step | Question to answer | Where |
| --- | --- | --- |
| 1 | What data does it store? | Plan the table: names, types, required, unique |
| 2 | What do users send and receive? | Plan the request and the resource fields |
| 3 | Which permission controls it? | `src/constant/permission_type.rs` |
| 4 | Is there a similar feature to copy? | `examples` is the reference resource |
| 5 | Is it a standard CRUD action? | If not, make a sub-resource module, never a custom verb on an existing handler |
| 6 | Does a test describe the rule? | Write the test before or with the code |
| 7 | Does the documentation match? | `docs/openapi.json` via the generator |
| 8 | Does the gate pass? | `scripts/check.sh` |

## 6. Try it: add a `Tag` resource

This example adds a small resource called **Tags** with a single field, `name`. It touches every layer once. Work through it in order.

**Step 1. Create the migration.**

```bash
laravel make:migration create_tags_table
```

Open the new file in `database/migrations/` and write:

```rust,laravel
use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("tags", |table| {
            table.id();
            table.string("name").unique();
            table.timestamps();
        })
        .await
}
```

Run `laravel migrate`.

**Step 2. Create the model.** Create `src/models/tag.rs`, copying the shape of `src/models/example.rs`:

```rust,laravel
use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct Tag {
    pub id: i64,
    pub name: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
```

Export it in `src/models/mod.rs` with `mod tag;` and `pub use tag::Tag;`.

**Step 3. Create the request.** Create `src/http/requests/admin/tag_request.rs`:

```rust,laravel
use laravel::prelude::*;

use crate::models::Tag;

#[laravel::input(fills = Tag)]
#[validate(anyone)]
pub struct StoreTagRequest {
    #[validate(required, max_length(100), unique(Tag::name))]
    pub name: String,
}
```

Export it from `src/http/requests/admin/mod.rs`.

**Step 4. Create the action.** Create `src/actions/tags.rs`:

```rust,laravel
use laravel::model::create;
use laravel::prelude::*;

use crate::http::requests::admin::StoreTagRequest;
use crate::models::Tag;

pub async fn store(input: StoreTagRequest) -> laravel::Result<Tag> {
    create!(Tag { ..input }).await
}
```

Declare `pub mod tags;` in `src/actions/mod.rs`.

**Step 5. Create the handler.** Create `src/http/handlers/api/admin/tags.rs`, and declare it in `src/http/handlers/api/admin/mod.rs`:

```rust,laravel
use laravel::http::Created;
use laravel::prelude::*;

use crate::actions;
use crate::http::requests::admin::StoreTagRequest;
use crate::models::Tag;

pub async fn store(Valid(input): Valid<StoreTagRequest>) -> laravel::Result<Created<Tag>> {
    let tag = actions::tags::store(input).await?;

    Ok(Created(tag))
}
```

The project rule is that every response goes through an envelope and a resource. The `Created` response type comes from the framework's `responses.md` ("Created and no content"); check its exact form there. For a first version, returning the model is enough to learn the flow. Before the project is released, add a `TagResource` in `src/http/resources/`, as `example_resource.rs` shows.

**Step 6. Add the route.** In `src/routes/api.rs`, inside the admin group, add the route next to the other admin resources. Keep permissions on each action, as the existing code does. Then check it:

```bash
laravel route:list --path=tags
```

**Step 7. Write the test.** Create `tests/tags.rs`:

```rust,laravel
use app::models::Tag;
use laravel::testing::prelude::*;

#[laravel::test]
async fn an_admin_can_create_a_tag(app: Application) -> laravel::Result<()> {
    app.post("/api/admin/tags")
        .acting_as(&app::testing::super_admin().await?)
        .json(json!({ "name": "rust" }))
        .await
        .assert_created();

    Ok(())
}

#[laravel::test]
async fn a_tag_name_is_required(app: Application) -> laravel::Result<()> {
    app.post("/api/admin/tags")
        .acting_as(&app::testing::super_admin().await?)
        .json(json!({}))
        .await
        .assert_unprocessable();

    Ok(())
}
```

Run it:

```bash
cargo test tags
```

If a test fails, read the message. It names the status you got and the one you expected.

**Step 8. Run the gate.** When the tests pass:

```bash
scripts/check.sh
```

A new admin route without OpenAPI documentation makes the docs tests fail. That is the safety net working. Finish the docs in `src/http/handlers/api/openapi/` (copy `examples.rs`), register the module in `modules()`, then run `laravel openapi:generate` and the check again.

## 7. Try it: add a field to an existing resource

Adding a field is the most common change. This example adds a `subtitle` to `examples`.

1. **Migration**: `laravel make:migration add_subtitle_to_examples_table`. Write a new migration that adds the column. Never edit an old migration that has already run; the framework's rule is forward-only.
2. **Model**: add `pub subtitle: Option<String>,` to `src/models/example.rs`. Optional fields are `Option`.
3. **Request**: add the field to `StoreExampleRequest` and `UpdateExampleRequest` in `src/http/requests/admin/example_request.rs`, with rules if needed.
4. **Resource**: add it to the admin and website resources, `src/http/resources/example_resource.rs` and `website/example_resource.rs`.
5. **Language**: add the field name under `attributes` in both `lang/en.json` and `lang/ar.json`.
6. **Test**: add an assertion to `tests/examples.rs` that the field is returned.
7. **Docs**: add the property to the schema in `src/http/docs/schemas/example.rs`, then run `laravel openapi:generate`.
8. **Gate**: `scripts/check.sh`.

## 8. Common mistakes and how to fix them

| Symptom | Likely cause | Fix |
| --- | --- | --- |
| Your file is ignored; nothing happens | The module is not declared in its parent `mod.rs` or `lib.rs` | Add `pub mod` or `mod` |
| "this function can't handle requests" | Body-reading argument is not last | Move `Valid<T>` last, or add `#[debug_handler]` |
| `route:list` misses your route | Route was added outside the registered group | Check `src/routes/api.rs` |
| Docs test fails after a new route | Route has no OpenAPI module | Register it in `modules()`, then regenerate |
| 422 with an unexpected message | Translation key missing | Add it to both `lang/en.json` and `lang/ar.json` |
| Admin gets 403 | Permission missing | Give the role `MANAGE_<SECTION>` or the specific permission |
| `scripts/check.sh` fails on `fmt` | Formatting | Run `cargo fmt`, then check again |
| Tests pass but the app behaves differently | Test used a fake or factory state that differs from production | Read the test setup and seed data |

## 9. Checklist before you say "done"

- [ ] The change follows an existing pattern, from `examples` or the docs.
- [ ] Every new module is declared.
- [ ] Every admin action has a permission and a `403` test.
- [ ] Every new field is in both language files.
- [ ] `laravel openapi:generate` was run, and the diff was reviewed.
- [ ] `scripts/check.sh` ends with `All checks passed.`
- [ ] You asked the owner before committing or pushing.

## 10. Where to go next

- Read `features/auth/README.md` before touching login, tokens or permissions. Those areas are real but not audited.
- Read `docs/07-conventions.md` for naming rules.
- Read `docs/08-testing.md` for how the tests are organised.
- Read the framework's `documentation.md` when an API is unclear.

---
