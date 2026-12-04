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
