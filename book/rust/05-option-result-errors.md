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
