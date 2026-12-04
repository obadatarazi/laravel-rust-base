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
