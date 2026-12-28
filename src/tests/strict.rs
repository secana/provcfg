//! `Config::deny_unknown_keys`

use super::fixtures::*;
use crate as provcfg;
use crate::sources::KeyValueSource;
use crate::*;

/// The keys of the [`Error::UnknownKeys`] of a strict build with `source`,
/// empty if it succeeds.
fn unknown_keys<T: Provenance>(source: impl Source + Send + Sync + 'static) -> Vec<String> {
    let config = Config::new().deny_unknown_keys().add_source(source);
    match config.build::<T>() {
        Ok(_) => Vec::new(),
        Err(Error::UnknownKeys { keys, .. }) => keys,
        Err(error) => panic!("unexpected error: {error}"),
    }
}

#[test]
fn unknown_keys_are_ignored_unless_denied() {
    let source = || KeyValueSource::new("rows", [("nmae", "a"), ("name", "b")]);

    let lenient = Config::new()
        .add_source(source())
        .build::<AppConfigProv>()
        .unwrap();
    let strict = Config::new()
        .deny_unknown_keys()
        .add_source(source())
        .build::<AppConfigProv>()
        .err()
        .expect("an unknown key");

    assert_eq!(lenient.name.value(), "b");
    assert_eq!(
        strict.to_string(),
        r#"unknown settings in source "rows": nmae"#
    );
}

#[cfg(feature = "toml")]
#[test]
fn every_unknown_key_of_a_file_is_named() {
    use crate::sources::TomlStr;

    #[derive(serde::Deserialize, serde::Serialize, Clone, Default)]
    struct Host {
        name: String,
    }
    #[derive(serde::Deserialize, Clone, Default, Configurable)]
    struct Structured {
        hosts: Vec<Host>,
        labels: HashMap<String, String>,
    }

    let app = |content: &str| unknown_keys::<AppConfigProv>(TomlStr::new("file", content));
    let structured = |content: &str| unknown_keys::<StructuredProv>(TomlStr::new("file", content));
    let renamed = |content: &str| unknown_keys::<RenamedProv>(TomlStr::new("file", content));
    let skipped = |content: &str| unknown_keys::<WithSkippedProv>(TomlStr::new("file", content));
    let rows: [(&str, Vec<String>, &[&str]); 7] = [
        ("known keys", app("name = 'a'\n[database]\nport = 1"), &[]),
        (
            "several keys",
            app("nmae = 'a'\n[database]\nprot = 1"),
            &["database.prot", "nmae"],
        ),
        ("a section", app("[databse]\nport = 1"), &["databse"]),
        (
            "a key inside a list",
            structured("[[hosts]]\nname = 'a'\n[[hosts]]\nnmae = 'b'\nname = 'b'"),
            &["hosts.1.nmae"],
        ),
        (
            "a map takes any key",
            structured("[labels]\nany = 'a'"),
            &[],
        ),
        ("a renamed field", renamed("HOSTNAME = 'a'"), &[]),
        (
            "a field hidden from provcfg",
            skipped("runtime_state = []"),
            &["runtime_state"],
        ),
    ];

    for (case, found, expected) in rows {
        assert_eq!(found, expected, "{case}");
    }
}

#[cfg(all(feature = "env", feature = "json"))]
#[test]
fn unknown_environment_keys_are_named_by_their_variable() {
    use crate::sources::EnvSource;

    #[derive(serde::Deserialize, serde::Serialize, Clone, Default)]
    struct Host {
        name: String,
    }
    #[derive(serde::Deserialize, Clone, Default, Configurable)]
    struct Settings {
        #[configurable(nested)]
        database: DatabaseConfig,
        hosts: Vec<Host>,
    }

    let variables = [
        // Hidden by the variables below it, so it holds no unknown key
        ("PROVCFG_STRICT_DATABASE", "{}"),
        ("PROVCFG_STRICT_DATABASE__PORT", "1"),
        ("PROVCFG_STRICT_DATABASE__Prot", "1"),
        ("PROVCFG_STRICT_DATABSE__HOST", "a"),
        ("PROVCFG_STRICT_DATABSE__PORT", "1"),
        ("PROVCFG_STRICT_HOSTS", r#"[{"name": "a", "prot": 1}]"#),
        ("PROVCFG_STRICT_CONFIG_FILE", "a.toml"),
    ];
    for (name, value) in variables {
        // SAFETY: no other test reads or writes these variables.
        unsafe { std::env::set_var(name, value) };
    }
    let source = EnvSource::new("env", "PROVCFG_STRICT")
        .with_json_values()
        .without_vars(|name| name == "CONFIG_FILE");
    for (name, _) in variables {
        // SAFETY: as above.
        unsafe { std::env::remove_var(name) };
    }

    assert_eq!(
        unknown_keys::<SettingsProv>(source),
        [
            "PROVCFG_STRICT_DATABASE__Prot",
            "PROVCFG_STRICT_DATABSE__HOST",
            "PROVCFG_STRICT_DATABSE__PORT",
            "PROVCFG_STRICT_HOSTS (0.prot)",
        ]
    );
}

#[test]
fn unknown_rows_are_named_by_their_key() {
    let rows = [("databse.host", "a"), ("name", "b"), ("databse.port", "1")];

    let found = unknown_keys::<AppConfigProv>(KeyValueSource::new("rows", rows));

    assert_eq!(found, ["databse.host", "databse.port"]);
}

#[cfg(feature = "cli")]
#[test]
fn a_partial_with_unset_fields_has_no_unknown_keys() {
    use crate::sources::CliSource;

    let partial = AppConfigPartial {
        name: Some("a".to_string()),
        database: None,
    };

    let found = unknown_keys::<AppConfigProv>(CliSource::new("cli", partial));

    assert_eq!(found, [] as [&str; 0]);
}

#[cfg(all(feature = "live", feature = "env"))]
#[test]
fn a_reload_with_an_unknown_key_keeps_the_config() {
    use crate::sources::EnvSource;

    let rows = DynamicSource::new("db", KeyValueSource::new("db", [("host", "a")]));
    let live = LiveConfig::<DatabaseConfigProv>::new(
        Config::new().deny_unknown_keys().add_source(rows.clone()),
    )
    .unwrap();

    // SAFETY: no other test reads or writes this variable.
    unsafe { std::env::set_var("PROVCFG_RELOAD_HOTS", "b") };
    rows.replace(EnvSource::new("env", "PROVCFG_RELOAD"));
    // SAFETY: as above.
    unsafe { std::env::remove_var("PROVCFG_RELOAD_HOTS") };

    match live.reload() {
        Err(Error::UnknownKeys { keys, .. }) => assert_eq!(keys, ["PROVCFG_RELOAD_HOTS"]),
        other => panic!("expected an unknown key, got {other:?}"),
    }
    assert_eq!(live.load().host.value(), "a");
}
