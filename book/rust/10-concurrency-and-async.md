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
