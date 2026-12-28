# provcfg

A Rust config loader that tracks where each value came from.

`provcfg` (provenance config) layers configuration sources (compiled-in
defaults, files, environment variables, CLI flags) into one struct, and keeps
the *provenance* of every leaf field: which source set the active value, and
which earlier sources it overrode.

## Choosing between provcfg and `config`

For most projects the [`config`](https://crates.io/crates/config) crate is the
better fit. It is mature, supports more formats, and is less ceremony if all
you need is the merged result.

Use `provcfg` when you need to know which source set each value, for example:

- a settings page that labels each field "from file" / "from env" / "default";
- diagnosing "why is this value set to that?" across layered sources;
- an admin UI that renders the effective config together with its origin.

If you never ask "where did this come from?", prefer `config`.

## What it does

Derive `Configurable` on a plain config struct. `Config::build` returns a
companion `*Prov` struct whose every leaf is a `ValueHistory`: the value paired
with the `Source` it came from.

```rust
use provcfg::{Category, Config, Configurable};

#[derive(Configurable, serde::Deserialize, Clone, Default)]
struct Settings {
    host: String,
    port: u16,
}

// `APP_HOST=db.internal` is set in the environment; `APP_PORT` is not.
let settings = Config::new()
    .add_env("APP")
    .build::<SettingsProv>()
    .unwrap();

assert_eq!(settings.host.value(), "db.internal");
assert_eq!(settings.host.source().category(), Category::Env);

// `port` was set by nobody, so it falls back to the compiled-in default.
assert_eq!(settings.port.value(), &0);
assert_eq!(settings.port.source().category(), Category::Default);
```

## Layering sources

Sources are applied in the order they are added. A later source overrides an
earlier one for any leaf it sets. Unset leaves keep the earlier value, and the
overridden values stay in each leaf's history.

```rust
// `from_cli` is a `SettingsPartial` (every field an `Option`) produced by a
// CLI parser; here it carries only `port = 9090`.
let settings = Config::new()
    .add_toml_str("defaults.toml", "host = \"localhost\"\nport = 8080")
    .add_env("APP")        // environment has APP_HOST=db.internal
    .add_cli(from_cli)     // command line had --port 9090
    .build::<SettingsProv>()
    .unwrap();

assert_eq!(settings.host.value(), "db.internal");           // env overrode the file
assert_eq!(settings.host.source().category(), Category::Env);
assert_eq!(settings.port.value(), &9090);                   // cli overrode the file
assert_eq!(settings.port.source().category(), Category::Cli);
```

## Inspecting provenance

`sources_map` returns a flat `dotted.path -> Category` map for a settings UI:

```rust
let map = settings.sources_map();
assert_eq!(map.get("host"), Some(&Category::Env));
assert_eq!(map.get("port"), Some(&Category::Cli));
```

`walk_leaves` visits every leaf with its value, category, and a secret flag, so
an effective-config view can redact sensitive fields:

```rust
settings.walk_leaves("", &mut |path, value, category, is_secret| {
    let shown = if is_secret {
        "<redacted>".to_string()
    } else {
        serde_json::to_string(value).unwrap()
    };
    println!("{path} = {shown}  ({})", category.as_str());
});
```

## Field attributes

```rust
#[derive(Configurable, serde::Deserialize, Clone, Default)]
struct Settings {
    #[configurable(nested)]               // recurse, tracking provenance per leaf
    database: DatabaseConfig,
    #[configurable(secret)]               // redact in UIs (ValueHistory::is_secret)
    api_token: Secret,
    #[configurable(rename = "LOG_LEVEL")] // rename source key (verbatim for file formats; lowercase alias for env)
    log_level: String,
    #[configurable(env_list)]             // accept "a,b,c" for a Vec<String>
    allowed_hosts: Vec<String>,
    #[configurable(skip)]                 // keep on the struct, hide from provcfg
    runtime_cache: Cache,
}
```

`provcfg::Secret` is a string that prints a mask in `Debug` and `Display` and
gives its value only through `expose()`. Serializing it writes the real value,
so still redact fields marked `secret` in a rendered config.

## Rejecting unknown keys

By default a key that is not a setting is ignored, so a typo silently keeps the
default. `deny_unknown_keys` makes it an error that names all unknown keys of
the source, environment variables by their full name:

```rust
let settings = Config::new()
    .deny_unknown_keys()
    .add_toml_file("app.toml")?
    .add_source(EnvSource::new("env", "APP").without_vars(|name| name == "CONFIG_FILE"))
    .build::<SettingsProv>()?;
// APP_DATABASE__PROT=5432:
// unknown settings in source "env": APP_DATABASE__PROT
```

`without_vars` leaves out variables that share the prefix but are not settings.
The docs of `Config::deny_unknown_keys` list the types whose unknown keys serde
does not report.

## Key/value sources

`KeyValueSource` takes flat `dotted.key -> string` entries, such as the rows
of a settings table, and reports `Category::Database`. Values are converted to
the field type the same way env values are. It is always available and has no
dependencies; load the entries yourself and hand them over:

```rust
use provcfg::sources::KeyValueSource;

let rows = [("database.port", "5432")];
let cfg = Config::new()
    .add_source(KeyValueSource::new("settings-db", rows))
    .build::<SettingsProv>()
    .unwrap();
```

With the `json` feature, `with_json_values()` lets one entry hold a list, map,
struct or enum with data as JSON, such as `hosts = [{"name": "a"}]` for a
`Vec<Host>`. Scalars and strings stay plain text. `EnvSource` has the same
option, for `APP_HOSTS='[{"name": "a"}]'`.

## Database sources

The `provcfg-sea-orm` crate reads settings from SQLite or PostgreSQL through
[SeaORM](https://www.sea-ql.org/SeaORM/). Settings live in a key/value table,
`provcfg_settings` (`namespace`, dotted `key`, text `value`), created by the
migrations in `provcfg_sea_orm::migration::migrations()`. `load` turns one
namespace into a `KeyValueSource`:

```rust
let cfg = Config::new()
    .add_toml_file("app.toml")?
    .add_source(provcfg_sea_orm::load(&db, "billing").await?)
    .add_env("APP")
    .build::<SettingsProv>()?;
```

Enable the `sqlite` and/or `postgres` feature of `provcfg-sea-orm`. It selects
no async runtime or TLS backend; enable one (for example `runtime-tokio-rustls`)
on your own `sea-orm` dependency.

For a config that follows the database at runtime, use `LiveSettings`. It
places the database layer where you want it, writes values back after
validating them, and with the `watch` feature applies changes made elsewhere
(PostgreSQL `LISTEN/NOTIFY`, revision polling on SQLite):

```rust
use provcfg_sea_orm::{LiveSettings, WatchOptions};

let settings = LiveSettings::<SettingsProv>::new(db, "billing", |rows| {
    Ok(Config::new().add_toml_file("app.toml")?.add_source(rows).add_env("APP"))
})
.await?;
tokio::spawn(settings.watch(WatchOptions::new()));

let outcome = settings.set("log_level", "debug").await?; // validated, stored, applied
for (path, category) in outcome.hidden {
    println!("{path} stored, but {} still overrides it", category.as_str());
}
let level = settings.load().log_level.value().clone();
```

Writes reject unknown paths and values that do not convert to the field type,
and report when env or CLI still override the written value. Strings and
numbers are stored as plain text, lists, maps and structs as JSON
(`set_value(path, &value)` serializes them), secrets included.

`LiveSettings::builder` adds rules for the whole config and limits what the
database may set. A batch writes several keys in one transaction, optionally
only if nobody changed the namespace since it was read:

```rust
let settings = LiveSettings::<SettingsProv>::builder(db, "billing")
    .read_only(["database", "listen"])        // needed before the database, or at startup only
    .validator(|config| check_unique_names(config)) // runs on every write, refresh and watch
    .build(|rows| Ok(Config::new().add_toml_file("app.toml")?.add_source(rows).add_env("APP")))
    .await?;

let revision = settings.revision(); // e.g. sent with a settings form
settings
    .batch()
    .set_value("hosts", &hosts)
    .unset("log_level")
    .expect_revision(revision)       // Error::Conflict if the namespace changed meanwhile
    .commit()
    .await?;
```

A write that fails any check stores nothing. Rows changed by other means that
fail them are not applied; the previous config stays current.

## Live reloading

With the `live` feature, `LiveConfig` rebuilds the config at runtime without a
restart. Wrap any source whose data can change in a `DynamicSource`, keep a
clone, and replace its data when it changes:

```rust
use provcfg::{DynamicSource, LiveConfig};

let db = DynamicSource::new("settings-db", provcfg_sea_orm::load(&conn, "billing").await?);
let live = LiveConfig::<SettingsProv>::new(
    Config::new().add_source(db.clone()).add_env("APP"),
)?;

live.on_change(|change| println!("changed: {:?}", change.changed));

// Later, when the settings table changed:
db.replace(provcfg_sea_orm::load(&conn, "billing").await?);
live.reload()?;

let port = *live.load().port.value();
```

- `load()` returns a consistent snapshot; a reload swaps the whole config at
  once.
- Files, environment variables and CLI arguments keep what they captured when
  they were added, and keep their priority. A database change that env or CLI
  overrides is recorded in `history()` but not reported as a change.
- A reload that fails to deserialize leaves the previous config in place.
- `LiveConfig::with_validator` checks every build with a function on the whole
  config; a rejected reload also keeps the previous config.
- `LiveConfig::preview(&dynamic, data)` builds the config as a replacement of
  `dynamic` would make it, without changing anything, to check data before it
  is stored.

## Custom sources

To support a format the built-ins don't cover (XML, a secret store), implement
the [`Source`] trait. Most sources build something that implements
`serde::Deserializer` (a `serde_json::Value` works fine) and erase it through
`erased_serde`:

```rust
use provcfg::erased_serde;
use provcfg::{Category, Config, Source};

struct MapSource { name: String, data: serde_json::Value }

impl Source for MapSource {
    fn name(&self) -> &str { &self.name }
    fn category(&self) -> Category { Category::Custom("map") }
    fn deserialize(
        &self,
        seed: &mut dyn for<'de> FnMut(
            &mut dyn erased_serde::Deserializer<'de>,
        ) -> Result<(), erased_serde::Error>,
    ) -> Result<(), erased_serde::Error> {
        let mut erased = <dyn erased_serde::Deserializer>::erase(&self.data);
        seed(&mut erased)
    }
}

let cfg = Config::new()
    .add_source(MapSource { name: "demo".into(), data: serde_json::json!({ "host": "x" }) })
    .build::<SettingsProv>()
    .unwrap();
```

Two contract notes:

- `Source::deserialize` is called synchronously from `Config::build`. I/O and
  async work belong in the source's constructor: fetch on `new`, store the
  materialized data, hand it out on demand.
- Convert your own error into `erased_serde::Error` via
  `<erased_serde::Error as serde::de::Error>::custom(my_error)`. `Config::build`
  wraps that in [`Error::Deserialize`] with the source's `name()`.

See the `Source` trait's rustdoc for the full doctested example.

[`Source`]: https://docs.rs/provcfg/latest/provcfg/trait.Source.html
[`Error::Deserialize`]: https://docs.rs/provcfg/latest/provcfg/enum.Error.html

## Cargo features

Only `env` is enabled by default; opt into the file and CLI sources you need.

| Feature       | Enables                            | Extra dependency         |
|---------------|------------------------------------|--------------------------|
| `env`         | `EnvSource` / `add_env` (default)  | none                     |
| `json`        | `JsonStr` / `add_json_*`, JSON values in key/value and env sources | `serde_json` |
| `toml`        | `TomlStr` / `add_toml_*`           | `toml`                   |
| `cli`         | `CliSource` / `add_cli`            | `serde_json`             |
| `live`        | `LiveConfig` / `DynamicSource`     | `arc-swap`, `serde_json` |
| `clap-derive` | `ClapArgs` derive (`provcfg-clap`) | `clap`                   |

```toml
[dependencies]
provcfg = { version = "0.1", features = ["toml", "cli"] }
```

## clap integration

With the `clap-derive` feature, derive `ClapArgs` alongside `Configurable` to
generate a clap-compatible args struct that flows straight into a CLI source.
See the `provcfg-clap` crate.

## License

Licensed under either of:

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or
  <https://www.apache.org/licenses/LICENSE-2.0>)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or
  <https://opensource.org/licenses/MIT>)

at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in the work by you, as defined in the Apache-2.0 license, shall
be dual-licensed as above, without any additional terms or conditions.
