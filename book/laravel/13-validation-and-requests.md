# Chapter 13: Validation and Requests

## You will learn

- How to describe a request's input as a Rust struct with `#[laravel::input]`.
- How to attach rules with `#[validate(...)]`, and why every input struct needs a `who may submit` rule.
- How validation errors reach the user, and how translations (`lang/en.json`, `lang/ar.json`) fit in.

## The idea

A client can send anything. A price can be negative, a name can be empty, an email can be nonsense. Validation checks the input **before** your code uses it. In Laravel for Rust you describe the input as a struct, and the framework runs the rules before your handler starts. Your handler receives only input that passes.

Compare this with Chapter 5: rules turn "parse and hope" into "typed and checked".

## An input struct

```rust,laravel
use laravel::prelude::*;

use crate::models::Post;

#[laravel::input(fills = Post)]
#[validate(anyone)]
pub struct StorePost {
    #[validate(required, max_length(255), unique(Post::title))]
    title: String,
    #[validate(required)]
    body: String,
}
```

Three things to notice:

1. `#[laravel::input(fills = Post)]` derives deserialisation and validation, and lets the struct fill a `Post` when you create one.
2. `#[validate(anyone)]` says who may submit the form. **Every** request-validated struct needs one of: `anyone`, `authenticated`, or an `authorize` function. A struct without one does not compile. This is a deliberate safety rule.
3. Each field's rules run in the order written. `required` first is a good habit.

A `String` field already rejects non-text. A `u32` field already rejects negative numbers and numbers too large for it. You only add rules for the *business* meaning.

## The handler

`Valid<T>` validates the body. It must be the last argument:

```rust,laravel
use laravel::model::create;
use laravel::prelude::*;

pub async fn store(Valid(form): Valid<StorePost>) -> laravel::Result<Redirect> {
    let post = create!(Post { ..form }).await?;

    Ok(redirect!(show, post.id))
}
```

If the input is invalid:

- a **form** request is redirected back with the errors and the old input;
- an **API** request gets a `422` response with a list of errors.

In this project's API, the `422` body looks like this:

```json
{
  "success": false,
  "error": "<a short message, translated>",
  "errors": { "title": ["<the message for the title rule>"] }
}
```

The text of each message depends on the user's language (below). The shape is what the project's envelope promises (`docs/05-api-json.md`). Check the exact output yourself with a test, rather than trusting this example.

## Common rules

| Rule | Meaning |
| --- | --- |
| `required` | The field must be present and not empty |
| `max_length(n)` | At most `n` characters |
| `unique(Model::column)` | No other row has this value |
| `unique(...)` with `ignore = route("…")` | Ignores the row being updated, so it can keep its own value |

The framework's `validation.md` lists rules for numbers, dates, formats such as email, files, database records, passwords and conditional rules. Look there before writing your own.

## Partial updates with `Sometimes<T>`

A `PUT` may send only some fields. Mark those fields `Sometimes<T>` so a missing field keeps its old value. This project uses that pattern for `UpdateExampleRequest` and similar update requests.

Create requests and update requests are usually two structs, because the first needs required fields and the second does not.

## Query strings: `Query<T>`

Filters come from the URL, such as `?search=foo&sort=title&limit=20`. They use `Query<T>` with a `#[laravel::query]` struct. The project's filter pattern is stricter than plain parsing:

- unknown sort columns are dropped, not an error;
- `limit` is clamped to 1 to 200;
- every filter is listed in a catalog that also feeds the OpenAPI documentation.

Chapter 18 builds one.

## Translations

Validation messages come from translation keys such as `validation.required` and `validation.max_length`. Every message used by the API must exist in both `lang/en.json` and `lang/ar.json`, and `cargo test` checks it.

Language is chosen by the `x-locale` header (`en` or `ar`), then `Accept-Language`, then English. Field names go under `attributes` in both files, for example `"title": "العنوان"`. Read `features/translations/README.md` in the project before adding a new field.

## Checking input yourself

Sometimes a rule depends on other data. Add an error after validation with the framework's error helpers, or validate a value outside a request. The framework guide `validation.md` shows both; keep the logic small and explicit.

## Try it

1. Create `StoreComment { #[validate(required, max_length(500))] body: String }` with `#[validate(anyone)]`.
2. Write a handler that stores it and returns a redirect.
3. Send an empty body with `curl -X POST … -H 'content-type: application/json' -d '{}'` and read the `422`.
4. Add an Arabic message for the new field in `lang/ar.json` and send `x-locale: ar`.

## Checkpoint

1. Why must every input struct declare `anyone`, `authenticated`, or an `authorize` function?
2. What is the difference between a create request and an update request with `Sometimes<T>`?
3. Why does a `u32` field not need a rule that checks for negative numbers?
