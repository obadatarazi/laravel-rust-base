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
