# Chapter 11: A Tour of Laravel for Rust

## You will learn

- What Laravel for Rust is, and how it relates to PHP Laravel, Axum and Tokio.
- How this project is laid out, and which folder owns which job.
- How a request travels from the network to your handler and back.

## What Laravel for Rust is

Laravel for Rust is a full-stack web framework. It is built on **Axum** (the HTTP layer) and **Tokio** (the async runtime) that you met in Chapter 10. On top of them it adds the features that PHP Laravel developers know: routing, middleware, sessions, validation, an ORM, migrations, queues, mail, testing helpers and a command-line tool.

It is **beta** software. The framework's own documentation says releases before 1.0 may change APIs. This book uses version 0.1.4, which this project depends on, and it teaches only APIs documented for that version.

The rule of this book: **never guess an API**. When in doubt, read the framework's bundled Markdown guides. They are shipped inside the crate at `~/.cargo/registry/src/.../laravel-rust-0.1.4/docs`. The project's AI assistant guide points to the same place.

## Your first project

You need Rust 1.99 or later, Node.js (for the frontend tools) and Git. Then:

```bash
laravel new my-app --rust
cd my-app
laravel dev
```

`laravel new --rust` creates the project, the `.env` file with a generated `APP_KEY`, and installs the frontend. `laravel dev` starts the server, a queue worker and the Vite frontend server. Visit `http://127.0.0.1:8000`.

The CLI is the `laravel` command. Two you will use constantly:

| Command | Purpose |
| --- | --- |
| `laravel route:list` | Lists every route, with its handler and middleware (`-v`) |
| `laravel migrate` | Runs database migrations that have not run yet |

Every other command is listed by `laravel list`.

## The project layout

This repository is the **laravel-rust-base** starter. Its layout follows the framework's conventions and adds a backend pattern modelled on the AromaCare Laravel PHP project. The important folders:

```text
src/
├── app.rs          configures the application: routes, middleware, errors, migrations
├── main.rs         starts the application
├── routes/         api.rs, web.rs, channels.rs: lists of URIs
├── http/
│   ├── handlers/   one module per resource: index, show, store, update, destroy
│   ├── requests/   validated input structs
│   ├── resources/  JSON shape of each model
│   ├── query_filter/ allow-listed filters, sorting and paging
│   ├── middleware/ admin gate, permission checks, locale
│   └── docs/       OpenAPI schemas
├── actions/        domain work: the functions handlers call
├── models/         database models, each with its factory and policy
├── events/ listeners/ jobs/ mail/   background and messaging code
├── config/         configuration structs
└── i18n/           languages
database/
├── migrations/     forward-only schema changes
lang/               en.json and ar.json translations
tests/              feature tests (HTTP level)
docs/               this project's own documentation
```

The single most useful habit: **handlers stay thin, actions do the work**. A handler reads typed input, calls one action, and returns a response.

## The request flow

When a client calls `POST /api/admin/examples` with a JSON body, the request passes these steps (see `docs/02-request-flow.md` in the project):

1. **Routing.** `src/routes/api.rs` matches the URI. Laravel adds the `/api` prefix.
2. **Middleware.** The admin group checks the kill switch, the bearer token, the admin user, and the permission.
3. **Extraction.** Handler arguments are built from the request. `Valid<T>` validates the body. If validation fails, the handler never runs.
4. **Handler.** Calls an action in `src/actions/`.
5. **Response.** The resource shapes the data; `api_base::created` wraps it in the JSON envelope.
6. **Errors.** Any error on `/api/*` becomes `{ "success": false, "error": ... }`.

This sequence is the heart of the framework. Every later chapter adds one step to it.

## Configuration

`.env` holds values that differ between machines and servers: database URL, API settings, secrets. Never commit it. Non-secret configuration lives in `src/config/` and is read through the framework's `config` helpers rather than scattered `env` calls.

The default database in this project is SQLite:

```ini
DB_CONNECTION=sqlite
DATABASE_URL=sqlite://storage/app/database.sqlite?mode=rwc
```

Framework docs describe PostgreSQL and MySQL too. You switch by changing the `database-*` feature on `laravel-rust` in `Cargo.toml`.

## Try it

1. Run `laravel new` and open the generated folder.
2. Run `laravel route:list` and find the route for `/api/examples`.
3. Open `src/app.rs` and list the four things `configure()` registers.

## Checkpoint

1. Which two Rust libraries is Laravel for Rust built on?
2. What is the job of a handler, and what is the job of an action?
3. Where do you read the framework's documentation when you are unsure of an API?
