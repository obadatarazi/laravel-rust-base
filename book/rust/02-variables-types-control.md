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
