//! Finds the keys of a source that match no setting, for
//! [`Config::deny_unknown_keys`](crate::Config::deny_unknown_keys).

use serde::de::DeserializeOwned;
use serde_ignored::Path;

/// Deserialize a value and collect the dotted path of every key it ignored.
pub(crate) fn deserialize<T: DeserializeOwned>(
    deserializer: &mut dyn erased_serde::Deserializer<'_>,
    unknown: &mut Vec<String>,
) -> Result<T, erased_serde::Error> {
    serde_ignored::deserialize(deserializer, |path| unknown.push(dotted(&path)))
}

/// The path as written in a source. The `Display` of [`Path`] also shows the
/// `Option`s and newtypes around a value, which the user did not write.
fn dotted(path: &Path<'_>) -> String {
    let (parent, key) = match path {
        Path::Root => return String::new(),
        Path::Seq { parent, index } => (parent, index.to_string()),
        Path::Map { parent, key } => (parent, key.clone()),
        Path::Some { parent }
        | Path::NewtypeStruct { parent }
        | Path::NewtypeVariant { parent } => return dotted(parent),
    };
    match dotted(parent) {
        parent if parent.is_empty() => key,
        parent => format!("{parent}.{key}"),
    }
}
