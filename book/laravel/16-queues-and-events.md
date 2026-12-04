# Chapter 16: Queues, Jobs and Events

## You will learn

- Why some work should happen after the response is sent, in a **queue**.
- How to write a job with `#[derive(Queueable)]` and `#[job]`, and dispatch it.
- How to run the worker, and how to test that a job was queued.

## Why queues

A user should not wait while your server sends fifty emails or processes an uploaded video. A **queue** stores that work as a *job*. The request finishes immediately, and a separate **worker** process runs the job in the background.

Use a queue for slow work, work that talks to other services, and work that can be retried. Use the framework's `task::background` only for small work that may be lost if the process restarts.

## Writing a job

From the framework's `queues.md`, a job is a struct plus an impl:

```rust,laravel
// src/jobs/process_podcast.rs
use laravel::queue::{Queueable, job};

use crate::models::Podcast;

#[derive(Queueable)]
pub struct ProcessPodcast {
    pub podcast_id: i64,
}

#[job]
impl ProcessPodcast {
    async fn handle(self) -> laravel::Result<()> {
        let podcast = Podcast::find_or_fail(self.podcast_id).await?;

        // process the podcast…

        Ok(())
    }
}
```

Three rules:

1. Jobs are **serialised** before they wait in the queue. Store plain data (IDs, strings, numbers), not open connections or file handles.
2. `handle` consumes `self`. It may also take services with `Inject<T>` and config with `Section<T>`.
3. A job can store a **model** directly. Laravel stores only its key and reloads a fresh copy when the job runs. If the row was deleted meanwhile, the job is dropped without running.

Jobs are discovered automatically: put them in `src/jobs/` and there is nothing to register.

## Dispatching

Dispatch with `dispatch()` on the job value:

```rust,laravel
ProcessPodcast { podcast_id: podcast.id }.dispatch().await?;
```

Options chain before dispatch: the queue name, a delay, and the connection. The framework's `queues.md` lists them under "Connections, queues, and delays". Dispatch inside a database transaction carefully: a job may run before the transaction commits. The guide's "Database transactions" section explains the behaviour.

## Configuration

By default the `database` driver stores jobs in a `jobs` table. The default connection is set by `QUEUE_CONNECTION`. Redis and Amazon SQS are supported through their own variables.

The migration for the table comes from a framework macro, in a migration file:

```rust,laravel
laravel::queue::tables!();
```

## Running the worker

```bash
laravel queue:work
laravel queue:work --queue=high,default
```

`laravel dev` starts a worker alongside the server during development. In production you run workers as their own processes, and restart them after each deploy so they load the new code. The guide's "Running workers in production" section covers process managers.

## Failed jobs

A job that keeps failing is moved to the `failed_jobs` table, where you can inspect and retry it. Limit retries and set timeouts per job, so one bad job cannot block the queue.

## Events and listeners

An **event** announces that something happened, such as "a post was published". **Listeners** react to it. Keep events small and named after the past tense (`PostPublished`). Group related events and listeners in `src/events/` and `src/listeners/`; a listener can itself be queued so the request does not wait.

## Testing jobs

Test that the right job is dispatched, without running it. `queue::fake()` intercepts jobs:

```rust,laravel
use laravel::queue;
use laravel::testing::prelude::*;

#[laravel::test]
async fn uploading_a_podcast_queues_processing(app: Application) {
    let queue = queue::fake();

    app.post("/podcasts").json(json!({ "title": "Episode 1" })).await.assert_redirect();

    queue.assert_pushed::<ProcessPodcast>();
    queue.assert_pushed_times::<ProcessPodcast>(1);
}
```

Test the job's own logic separately: create a row with a factory, build the job, call `handle`, and assert the result. The framework's `queues.md` "Testing a job" section shows the pattern.

## Try it

1. Write a `SendWelcomeEmail { user_id: i64 }` job whose `handle` loads the user with `User::find_or_fail` and returns `Ok(())`.
2. Dispatch it from a handler after a successful signup.
3. Write a test that calls the signup endpoint and asserts `assert_pushed::<SendWelcomeEmail>()`.

## Checkpoint

1. Why should a job store an ID rather than a live database connection?
2. What happens to a queued model whose row was deleted before the worker ran?
3. What is the difference between a job and an event?
