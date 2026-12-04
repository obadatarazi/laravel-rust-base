//! The strings in `lang/<code>.json`, flattened to dotted keys (`errors.not_found`).

use std::collections::{BTreeMap, HashMap};
use std::sync::OnceLock;

use serde_json::Value;

use super::{Locale, current};

type Catalog = BTreeMap<String, String>;

fn catalogs() -> &'static HashMap<Locale, Catalog> {
    static CATALOGS: OnceLock<HashMap<Locale, Catalog>> = OnceLock::new();

    CATALOGS.get_or_init(|| Locale::ALL.into_iter().map(|locale| (locale, parse(locale))).collect())
}

fn parse(locale: Locale) -> Catalog {
    let value: Value = serde_json::from_str(locale.source())
        .unwrap_or_else(|error| panic!("lang/{}.json is not valid JSON: {error}", locale.code()));

    let mut catalog = Catalog::new();
    flatten("", &value, &mut catalog);
    catalog
}

fn flatten(prefix: &str, value: &Value, catalog: &mut Catalog) {
    match value {
        Value::Object(map) => {
            for (key, value) in map {
                let key = if prefix.is_empty() {
                    key.clone()
                } else {
                    format!("{prefix}.{key}")
                };
                flatten(&key, value, catalog);
            }
        }
        Value::String(text) => {
            catalog.insert(prefix.to_owned(), text.clone());
        }
        other => {
            catalog.insert(prefix.to_owned(), other.to_string());
        }
    }
}

/// Every key of a language, for tests and tooling.
pub fn keys(locale: Locale) -> impl Iterator<Item = &'static str> {
    catalogs()[&locale].keys().map(String::as_str)
}

/// The string for `key` in `locale`, else in [`Locale::FALLBACK`].
pub fn lookup(locale: Locale, key: &str) -> Option<&'static str> {
    let catalogs = catalogs();

    catalogs[&locale]
        .get(key)
        .or_else(|| catalogs[&Locale::FALLBACK].get(key))
        .map(String::as_str)
}

/// `key` in the current request's language, or the key itself when no language has it.
pub fn trans(key: &str) -> String {
    trans_in(current(), key, &[])
}

/// [`trans`] with `:name` placeholders replaced.
pub fn trans_with(key: &str, replace: &[(&str, &str)]) -> String {
    trans_in(current(), key, replace)
}

/// `key` in `locale` with `:name` placeholders replaced. Longer names are replaced first, so
/// `:maximum` is not cut by `:max`.
pub fn trans_in(locale: Locale, key: &str, replace: &[(&str, &str)]) -> String {
    let mut text = lookup(locale, key).unwrap_or(key).to_owned();

    let mut replace = replace.to_vec();
    replace.sort_by_key(|(name, _)| std::cmp::Reverse(name.len()));

    for (name, value) in replace {
        text = text.replace(&format!(":{name}"), value);
    }

    text
}

/// A field's name in words: `attributes.<field>`, else `attributes.<last segment>`, else the last
/// segment with `_` as spaces. `translations.ar.title` reads "title" / "العنوان".
pub fn attribute(locale: Locale, field: &str) -> String {
    let last = field.rsplit('.').next().unwrap_or(field);

    lookup(locale, &format!("attributes.{field}"))
        .or_else(|| lookup(locale, &format!("attributes.{last}")))
        .map_or_else(|| last.replace('_', " "), str::to_owned)
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;

    #[test]
    fn every_language_has_every_key() {
        let english: BTreeSet<&str> = keys(Locale::DEFAULT).collect();

        for locale in Locale::ALL {
            let theirs: BTreeSet<&str> = keys(locale).collect();
            let missing: Vec<_> = english.difference(&theirs).collect();
            let extra: Vec<_> = theirs.difference(&english).collect();

            assert!(missing.is_empty(), "lang/{}.json is missing {missing:?}", locale.code());
            assert!(
                extra.is_empty(),
                "lang/{}.json has keys English lacks: {extra:?}",
                locale.code()
            );
        }
    }

    #[test]
    fn placeholders_are_kept_in_every_language() {
        let placeholders = |text: &str| -> BTreeSet<String> {
            text.split(':')
                .skip(1)
                .map(|rest| {
                    rest.chars()
                        .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                        .collect()
                })
                .filter(|name: &String| !name.is_empty())
                .collect()
        };

        for key in keys(Locale::DEFAULT) {
            let english = placeholders(lookup(Locale::DEFAULT, key).unwrap());

            for locale in Locale::ALL {
                assert_eq!(
                    placeholders(lookup(locale, key).unwrap()),
                    english,
                    "lang/{}.json `{key}` placeholders",
                    locale.code()
                );
            }
        }
    }

    #[test]
    fn replaces_placeholders_and_falls_back() {
        assert_eq!(
            trans_in(Locale::En, "validation.required", &[("attribute", "title")]),
            "The title field is required."
        );
        assert_eq!(
            trans_in(Locale::Ar, "validation.required", &[("attribute", "العنوان")]),
            "حقل العنوان مطلوب."
        );
        assert_eq!(trans_in(Locale::Ar, "no.such.key", &[]), "no.such.key");
        assert_eq!(attribute(Locale::Ar, "translations.ar.title"), "العنوان");
        assert_eq!(attribute(Locale::En, "first_name"), "first name");
    }
}
