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
