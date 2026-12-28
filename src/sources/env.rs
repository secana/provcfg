use std::collections::HashSet;

use super::tree::{StrNode, entry_names};
use crate::{Category, Source};

/// Reads configuration values from process environment variables.
///
/// All variables starting with `<prefix>_` are read once, when the source is
/// created, so later changes to the process environment never reach the
/// config, not even when it is built again. They are
/// collected into a tree that is then handed to serde for deserialization. Each `__` in the remainder of the
/// variable name introduces a nested level; the resulting segments are
/// lowercased to match partial-struct field names.
///
/// Every value is kept as the raw string and converted to whatever type the
/// target field asks for:
///
/// - `String` (and `&str`, `char`, unit enum variants) get the value
///   verbatim. `123456`, `true`, `null` and `"quoted"` all arrive unchanged.
/// - Numeric and `bool` fields parse the value (`8000`, `-1`, `0.5`, `true`).
///   A value that does not parse is a deserialize error naming the variable,
///   the value and the expected type.
/// - `Option<T>` fields are `Some` as soon as the variable is set, with the
///   value converted as `T`: `Option<String>` gets the raw string (`null`
///   included), `Option<u16>` parses it. An env var cannot set an option to
///   `None`; leave the variable unset to fall back to lower layers instead.
/// - Self-describing deserialization (`deserialize_any`, used by
///   `#[serde(untagged)]` and `#[serde(flatten)]`) sees a string.
///
/// A variable with the prefix whose name or value is not valid UTF-8 fails
/// [`Config::build`](crate::Config::build) with an error that names it. Other
/// variables are ignored.
///
/// Use [`Self::with_list_keys`] to tell the source which dotted paths should
/// be split on `,`. This is required for CSV-encoded list fields like
/// `Vec<String>`; each element is then converted like a single value, so
/// `Vec<u16>` works as well.
///
/// ```
/// use provcfg::{Category, Config, Configurable};
/// use provcfg::sources::EnvSource;
///
/// # #[derive(Configurable, serde::Deserialize, Clone, Default)]
/// # struct Settings {
/// #     host: String,
/// #     #[configurable(nested)]
/// #     database: Database,
/// # }
/// # #[derive(Configurable, serde::Deserialize, Clone, Default)]
/// # struct Database { port: u16 }
/// # unsafe {
/// #     std::env::set_var("DEMO_HOST", "db.internal");
/// #     std::env::set_var("DEMO_DATABASE__PORT", "5432");
/// # }
/// // `DEMO_HOST` sets `host`; `DEMO_DATABASE__PORT` sets the nested `database.port`.
/// let settings = Config::new()
///     .add_source(EnvSource::new("env", "DEMO"))
///     .build::<SettingsProv>()
///     .unwrap();
///
/// assert_eq!(settings.host.value(), "db.internal");
/// assert_eq!(settings.database.port.value(), &5432);
/// assert_eq!(settings.database.port.source().category(), Category::Env);
/// ```
pub struct EnvSource {
    name: String,
    /// `<prefix>_`
    prefix: String,
    /// `(name without "<prefix>_", value)`, sorted by the full variable name
    /// so variables that lowercase to the same path resolve deterministically:
    /// the later name wins.
    vars: Vec<(String, String)>,
    /// Names of variables with the prefix whose name or value is not UTF-8.
    not_utf8: Vec<String>,
    list_keys: HashSet<String>,
    json_values: bool,
}

impl EnvSource {
    /// Create an environment source. `name` is a human-readable label used in
    /// error messages; only variables starting with `<prefix>_` are read, and
    /// only now.
    pub fn new(name: impl Into<String>, prefix: impl AsRef<str>) -> Self {
        let prefix_with_sep = format!("{}_", prefix.as_ref());
        let mut vars = Vec::new();
        let mut not_utf8 = Vec::new();
        // Not `std::env::vars`, which panics on any variable that is not UTF-8
        for (key, value) in std::env::vars_os() {
            let shown = key.to_string_lossy();
            let Some(rest) = shown.strip_prefix(&prefix_with_sep) else {
                continue;
            };
            match (key.to_str(), value.into_string()) {
                (Some(_), Ok(value)) => vars.push((rest.to_string(), value)),
                _ => not_utf8.push(shown.into_owned()),
            }
        }
        vars.sort_by(|a, b| a.0.cmp(&b.0));
        not_utf8.sort();
        Self {
            name: name.into(),
            prefix: prefix_with_sep,
            vars,
            not_utf8,
            list_keys: HashSet::new(),
            json_values: false,
        }
    }

    /// Leave out the variables for which `is_other` returns `true`. It gets the
    /// name without `<prefix>_`. Use it with
    /// [`Config::deny_unknown_keys`](crate::Config::deny_unknown_keys) for
    /// variables that share the prefix but are not settings, such as the path
    /// of the config file:
    ///
    /// ```
    /// use provcfg::sources::EnvSource;
    ///
    /// let source = EnvSource::new("env", "APP").without_vars(|name| name == "CONFIG_FILE");
    /// ```
    #[must_use]
    pub fn without_vars(mut self, is_other: impl Fn(&str) -> bool) -> Self {
        self.vars.retain(|(rest, _)| !is_other(rest));
        self.not_utf8
            .retain(|name| !name.strip_prefix(&self.prefix).is_some_and(&is_other));
        self
    }

    /// Mark a set of dotted paths (`"section.field"`) as CSV-encoded lists.
    /// Values for those paths are split on `,` and handed to serde as a
    /// sequence, so `MYAPP_SECTION__ITEMS=foo,bar` becomes
    /// `["foo", "bar"]` for `items: Vec<String>` fields.
    ///
    /// Whitespace around each element is trimmed. An empty value yields an
    /// empty list. Paths are matched case-insensitively (env var segments are
    /// always lowercased internally), so pass the path in either case.
    #[must_use]
    pub fn with_list_keys<I, S>(mut self, keys: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.list_keys
            .extend(keys.into_iter().map(|k| k.into().to_lowercase()));
        self
    }

    /// Parse a value as JSON when its field is a list, map, struct or enum
    /// with data, so `MYAPP_HOSTS='[{"name": "a"}]'` sets a `Vec<Host>`. Other
    /// values are converted as described above. See
    /// [`KeyValueSource::with_json_values`](crate::sources::KeyValueSource::with_json_values).
    #[cfg(feature = "json")]
    #[must_use]
    pub fn with_json_values(mut self) -> Self {
        self.json_values = true;
        self
    }
}

impl Source for EnvSource {
    fn name(&self) -> &str {
        &self.name
    }

    fn category(&self) -> Category {
        Category::Env
    }

    fn key_names(&self, path: &str) -> Vec<String> {
        let entries = self.vars.iter().map(|(rest, _)| {
            let key = segments(rest).join(".");
            (key, format!("{}{rest}", self.prefix))
        });
        entry_names(entries, path)
    }

    fn deserialize(
        &self,
        seed: &mut dyn for<'de> FnMut(
            &mut dyn erased_serde::Deserializer<'de>,
        ) -> Result<(), erased_serde::Error>,
    ) -> Result<(), erased_serde::Error> {
        if !self.not_utf8.is_empty() {
            return Err(<erased_serde::Error as serde::de::Error>::custom(format!(
                "environment variables that are not valid UTF-8: {}",
                self.not_utf8.join(", ")
            )));
        }
        let entries = self
            .vars
            .iter()
            .map(|(rest, value)| (segments(rest), value.clone()))
            .collect();
        StrNode::from_entries(entries, &self.list_keys, self.json_values)
            .feed(seed, |path| self.key_names(path))
    }
}

/// The path a variable sets, from its name without the prefix.
fn segments(rest: &str) -> Vec<String> {
    rest.split("__").map(str::to_lowercase).collect()
}
