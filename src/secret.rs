use std::fmt;

use serde::de::{self, Unexpected, Visitor};
use serde::{Deserialize, Deserializer};

/// A string that must not appear in logs or output, such as a password or a
/// token. `Debug` and `Display` print [`MASK`](Self::MASK); only
/// [`expose`](Self::expose) gives the value.
///
/// **Serializing writes the real value**, because `CliSource` passes partials
/// on through serde. So mark the field `#[configurable(secret)]` as well, and
/// redact it where you serialize the config or render it with
/// [`walk_leaves`](crate::Provenance::walk_leaves).
///
/// The error of a value that is read as a `Secret` but is not a string does not
/// show the value. Two others can: a TOML file quotes the line an error is
/// about, and a JSON or TOML file shows a string where a list or struct of
/// secrets is expected.
///
/// ```
/// use provcfg::sources::KeyValueSource;
/// use provcfg::{Config, Configurable, Secret};
///
/// #[derive(Configurable, serde::Deserialize, Clone, Default)]
/// struct Settings {
///     #[configurable(secret)]
///     token: Secret,
/// }
///
/// let settings = Config::new()
///     .add_source(KeyValueSource::new("rows", [("token", "s3cret")]))
///     .build::<SettingsProv>()
///     .unwrap();
///
/// assert_eq!(settings.token.value().to_string(), Secret::MASK);
/// assert_eq!(settings.token.value().expose(), "s3cret");
/// ```
#[derive(Clone, Default, PartialEq, Eq, serde::Serialize)]
#[serde(transparent)]
pub struct Secret(String);

impl Secret {
    /// What is printed in place of the value.
    pub const MASK: &'static str = "********";

    pub fn new(value: impl Into<String>) -> Self {
        Self(value.into())
    }

    /// The real value.
    #[must_use]
    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for Secret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(Self::MASK)
    }
}

impl fmt::Display for Secret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(Self::MASK)
    }
}

impl<'de> Deserialize<'de> for Secret {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        // Not `deserialize_string`: some formats show the value in its error
        deserializer.deserialize_any(SecretVisitor)
    }
}

struct SecretVisitor;

/// Reject a scalar without showing it, unlike the default of [`Visitor`].
macro_rules! reject {
    ($($visit:ident: $ty:ty),* $(,)?) => {
        $(
            fn $visit<E: de::Error>(self, _: $ty) -> Result<Secret, E> {
                Err(E::invalid_type(Unexpected::Other("another type"), &self))
            }
        )*
    };
}

impl Visitor<'_> for SecretVisitor {
    type Value = Secret;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a string")
    }

    fn visit_str<E: de::Error>(self, value: &str) -> Result<Secret, E> {
        Ok(Secret::new(value))
    }

    fn visit_string<E: de::Error>(self, value: String) -> Result<Secret, E> {
        Ok(Secret(value))
    }

    reject! {
        visit_bool: bool,
        visit_i64: i64,
        visit_i128: i128,
        visit_u64: u64,
        visit_u128: u128,
        visit_f64: f64,
    }
}
