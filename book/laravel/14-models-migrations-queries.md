# Chapter 14: Models, Migrations and Queries

## You will learn

- How a `#[model]` struct maps to a table, and how migrations create that table.
- How to read, create, update and delete rows with typed queries.
- How factories create test data, and how relationships are declared.

## Migrations: the schema under version control

Schema changes live in `database/migrations/` as Rust files. Each file has one `migrate` function that runs once per database. The project's example table, `database/migrations/2026_12_02_000000_create_examples_table.rs`, reads like this:

```rust,laravel
use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("examples", |table| {
            table.id();
            table.string("title").unique();
            table.string("slug").index();
            table.text("description").nullable();
            table.boolean("publish").default(false);
            table.timestamps();
        })
        .await
}
```

Key facts:

- The file name starts with a UTC timestamp, so migrations run in the order you made them. Generate new ones with `laravel make:migration create_categories_table`.
- Migrations are **forward-only**. There is no `down`. To undo a change, write a new migration. Dropping a column in production can destroy data.
- The schema builder writes the right SQL for each database.
- Run them with `laravel migrate`. Each run records what it did in a `migrations` table.
- Put each table change in its own file on MySQL, because MySQL commits DDL statements implicitly.

## Models

A model is a struct annotated with `#[model]`. Each field is a column:

```rust,laravel
use laravel::model::{model, HasMany};
use laravel::time::Timestamp;

#[model]
pub struct Example {
    pub id: i64,
    pub title: String,
    pub slug: String,
    pub description: Option<String>,
    #[default]
    pub publish: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub translations: HasMany<ExampleTranslation>,
}
```

Rules from the framework's `models.md`:

- The table name is the struct name in snake case, made plural: `Example` becomes `examples`, `Category` becomes `categories`. Override with `#[model(table = "...")]`.
- `Option<T>` means a nullable column.
- `#[default]` marks a column with a database default, so you may omit it when creating and receive the stored value back.
- `#[has_many]` and `#[belongs_to]` declare relationships. Those fields are not columns.
- The primary key is `id` by default. An `i64` key is assigned by the database.
- `#[model]` derives `Clone`, `Debug` and `Serialize`, and generates `query`, `find`, `create`, `update` and `delete`. Do not name a field with one of those words.

A model file can also hold its factory and its policy, in the same file. The project's `src/models/example.rs` shows the full pattern.

## Reading rows

```rust,laravel
use laravel::prelude::*;

use crate::models::Post;

pub async fn index() -> laravel::Result<Json<Vec<Post>>> {
    let posts = Post::query()
        .filter(Post::votes.gt(100) & Post::published_at.is_not_null())
        .order_by(Post::published_at.desc())
        .get()
        .await?;

    Ok(Json(posts))
}
```

Typed columns such as `Post::votes` carry their Rust type, so comparing them with a string fails at compile time instead of at runtime. Combine conditions with `&` (and) and `|` (or).

Common readers:

| Call | Returns |
| --- | --- |
| `Post::find(id)` | `Option<Post>` |
| `.get()` | every matching row, as `Vec` |
| `.count()` | how many rows match |
| `.paginate(n)` | one page of rows, with the page number read from `?page=` |

Always pair pagination with a deterministic `ORDER BY`, ending with `id` as a tie-breaker, so pages never repeat or skip rows.

## Writing rows

Create with `create!`, usually from a validated fill struct (Chapter 13):

```rust,laravel
use laravel::model::create;

let post = create!(Post { ..input }).await?;
```

Update with `update!`. For a `PATCH` that sends only some fields, use the fields you got:

```rust,laravel
use laravel::model::update;

update!(user { ..input }).await?;
```

To delete, use the model's `delete` operation. The framework's `models.md` ("Deleting models") shows the exact call; check it there rather than guessing.

## The query builder

Models are built on the query builder, which also works on any table without a model:

```rust,laravel
use laravel::db::{self, col};

let active: u64 = db::table("users")
    .filter(col("active").eq(true))
    .count()
    .await?;
```

To process thousands of rows without loading them all, use `chunk_by_id`. It returns pages of rows ordered by an integer key, so the loop can update rows while it reads them.

## Factories: test data

A factory creates realistic rows for tests and seeding. From `src/models/example.rs`:

```rust,laravel
#[factory(Example)]
pub struct ExampleFactory;

impl ExampleFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Example> {
        let title = fake.sentence();

        create!(Example {
            slug: title.slug(),
            title,
            description: fake.paragraph(),
            publish: true,
        })
    }

    pub fn draft(self) -> Self {
        self.state(|example, _| example.publish(false))
    }
}
```

Then a test can say `Example::factory().draft().create().await?`. Chapter 17 uses factories in tests.

## Relationships in brief

`#[belongs_to]` on the child and `#[has_many]` on the parent connect rows. Load them on demand rather than always. The framework's `model-relationships.md` explains eager loading, `with_count` and how to avoid N+1 queries. An N+1 query, one query per item in a list, is the most common performance mistake.

## Try it

1. Write a migration that creates a `categories` table with `name` (unique), `slug`, and timestamps. Use `laravel make:migration create_categories_table` to start.
2. Create the matching `Category` model with `#[model]`.
3. Write a function that returns every published category, ordered by name.

## Checkpoint

1. Why are migrations forward-only in Laravel for Rust?
2. What does `#[default]` change about `create!`?
3. Why should every paginated query end its `ORDER BY` with `id`?
