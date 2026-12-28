//! Reads the sections of a config: its fields marked `#[configurable(nested)]`.

use std::fmt;
use std::marker::PhantomData;

use serde::de::value::MapAccessDeserializer;
use serde::de::{self, MapAccess, Unexpected, Visitor};
use serde::{Deserialize, Deserializer};

/// What the error of a value in place of a section says it expected.
pub(crate) const EXPECTED: &str = "a section";

/// The name under which a section is requested, so that a source that keeps
/// sections as text knows that it has to parse the text.
pub(crate) const NAME: &str = "$provcfg::section";

/// Deserialize a section. The error of any other value leaves the value out: it
/// may be a secret whose key was forgotten, such as `APP_LOGIN=s3cret` instead
/// of `APP_LOGIN__PASSWORD=s3cret`.
pub fn deserialize<'de, D, T>(deserializer: D) -> Result<Option<T>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    let section = Option::<Section<T>>::deserialize(deserializer)?;
    Ok(section.map(|Section(partial)| partial))
}

struct Section<T>(T);

impl<'de, T: Deserialize<'de>> Deserialize<'de> for Section<T> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        // Not `deserialize_map`: some formats show the value in its error
        deserializer.deserialize_newtype_struct(NAME, SectionVisitor(PhantomData))
    }
}

struct SectionVisitor<T>(PhantomData<T>);

/// The generated type without its modules. It tells which section is meant when
/// a source has no key in its errors, such as JSON.
fn type_name<T>() -> &'static str {
    let name = std::any::type_name::<T>();
    name.rsplit("::").next().unwrap_or(name)
}

/// Reject a value without showing it, unlike the default of [`Visitor`].
macro_rules! reject {
    ($($visit:ident: $ty:ty),* $(,)?) => {
        $(
            fn $visit<E: de::Error>(self, _: $ty) -> Result<Section<T>, E> {
                Err(E::invalid_type(Unexpected::Other("a single value"), &self))
            }
        )*
    };
}

impl<'de, T: Deserialize<'de>> Visitor<'de> for SectionVisitor<T> {
    type Value = Section<T>;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{EXPECTED} ({})", type_name::<T>())
    }

    fn visit_newtype_struct<D: Deserializer<'de>>(self, value: D) -> Result<Section<T>, D::Error> {
        value.deserialize_any(self)
    }

    fn visit_map<A: MapAccess<'de>>(self, map: A) -> Result<Section<T>, A::Error> {
        T::deserialize(MapAccessDeserializer::new(map)).map(Section)
    }

    reject! {
        visit_bool: bool,
        visit_i64: i64,
        visit_i128: i128,
        visit_u64: u64,
        visit_u128: u128,
        visit_f64: f64,
        visit_str: &str,
    }
}
