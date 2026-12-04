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
