//! Translated validation messages.
//!
//! Laravel's built-in rule messages are English. The validation guide lets a rule carry its own
//! message (`required.message("...")`) and fills placeholders such as `:max` into it. So request
//! structs use a **translation key** as the message, with the rule's values after `|`:
//!
//! ```text
//! #[validate(
//!     required.message("validation.required"),
//!     max_length(255).message("validation.max_length|max=:max"),
//! )]
//! ```
//!
//! Laravel fills `:max` (`validation.max_length|max=255`), and the API error renderer turns the
//! key into `lang/<code>.json`'s text with `:attribute` = the field's translated name. A message
//! that is not a known `validation.*` key (a rule without `.message`, or your own text) is sent
//! unchanged, in English.

use laravel::validation::InvalidInput;
use serde_json::{Map, Value};

use super::{Locale, attribute, lookup, trans_in};

/// One message: `validation.<rule>|name=value|...` becomes the translated sentence.
pub fn translate_message(locale: Locale, field: &str, message: &str) -> String {
    let mut parts = message.split('|');
    let key = parts.next().unwrap_or_default();

    if !key.starts_with("validation.") || lookup(locale, key).is_none() {
        return message.to_owned();
    }

    let name = attribute(locale, field);
    let mut replace = vec![("attribute", name.as_str())];
    replace.extend(parts.filter_map(|part| part.split_once('=')));

    trans_in(locale, key, &replace)
}

/// The API's `error` (first message, plus how many more, as Laravel's own summary does) and
/// `errors` (field → translated messages, in Laravel's order).
pub fn translate_invalid_input(locale: Locale, input: &InvalidInput) -> (String, Value) {
    let mut errors = Map::new();
    let mut all = Vec::new();

    for (field, messages) in input.errors() {
        let translated: Vec<String> = messages
            .iter()
            .map(|message| translate_message(locale, field, message))
            .collect();

        all.extend(translated.iter().cloned());
        errors.insert(field.clone(), Value::from(translated));
    }

    let summary = match all.split_first() {
        None => trans_in(locale, "validation.invalid", &[]),
        Some((first, [])) => first.clone(),
        Some((first, [_])) => format!("{first}{}", trans_in(locale, "validation.more_errors_one", &[])),
        Some((first, rest)) => {
            let count = rest.len().to_string();
            format!(
                "{first}{}",
                trans_in(locale, "validation.more_errors", &[("count", &count)])
            )
        }
    };

    (summary, Value::Object(errors))
}

/// Checks the keys of a `translations` map: each must be a supported language other than the
/// default (the default's text lives in the model's own columns).
///
/// Request structs check this too with `allowed_keys(..)`; this guard keeps the action safe if
/// that literal list and [`Locale`] ever disagree. Returns translation keys, so the renderer
/// shows the error in the request's language.
pub fn translation_locales<'a>(field: &str, keys: impl IntoIterator<Item = &'a String>) -> Result<(), InvalidInput> {
    let allowed: Vec<&str> = Locale::translatable().map(Locale::code).collect();

    if keys.into_iter().all(|key| allowed.contains(&key.as_str())) {
        return Ok(());
    }

    // Same field and message as the request's `allowed_keys(..)` rule.
    Err(InvalidInput::new().with(
        field,
        format!("validation.translation_locale|values={}", allowed.join(", ")),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_become_sentences() {
        assert_eq!(
            translate_message(Locale::En, "title", "validation.max_length|max=255"),
            "The title field must not be greater than 255 characters."
        );
        assert_eq!(
            translate_message(Locale::Ar, "title", "validation.max_length|max=255"),
            "يجب ألا يزيد حقل العنوان عن 255 حرفاً."
        );
        assert_eq!(
            translate_message(Locale::Ar, "title", "The title field is required."),
            "The title field is required."
        );
    }

    #[test]
    fn summaries_count_the_rest() {
        let input = InvalidInput::new()
            .with("title", "validation.required")
            .with("description", "validation.max_length|max=5000")
            .with("publish", "validation.boolean");

        let (summary, errors) = translate_invalid_input(Locale::En, &input);
        assert_eq!(summary, "The title field is required. (and 2 more errors)");
        assert_eq!(errors["publish"][0], "The publish field must be true or false.");

        let (summary, _) = translate_invalid_input(Locale::Ar, &input);
        assert_eq!(summary, "حقل العنوان مطلوب. (و2 أخطاء أخرى)");
    }

    #[test]
    fn only_translatable_languages_are_accepted() {
        let good = ["ar".to_owned()];
        assert!(translation_locales("translations", &good).is_ok());

        let bad = ["en".to_owned(), "fr".to_owned()];
        let errors = translation_locales("translations", &bad).unwrap_err();
        let fields: Vec<&String> = errors.errors().keys().collect();
        assert_eq!(fields, ["translations"]);

        let (summary, _) = translate_invalid_input(Locale::Ar, &errors);
        assert_eq!(summary, "حقل الترجمات يحتوي على لغة غير مدعومة. استخدم: ar.");
    }
}
