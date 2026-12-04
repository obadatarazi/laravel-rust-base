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
