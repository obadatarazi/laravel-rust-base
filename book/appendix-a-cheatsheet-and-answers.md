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
