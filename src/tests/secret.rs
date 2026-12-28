use crate as provcfg;
use crate::*;

#[derive(serde::Deserialize, Clone, Default, Configurable)]
struct Login {
    #[configurable(secret)]
    password: Secret,
}

#[test]
fn a_secret_prints_a_mask_and_exposes_its_value_only_on_request() {
    let secret = Secret::new("hunter2");

    assert_eq!(
        format!("{secret} {secret:?} {:?}", Some(&secret)),
        "******** ******** Some(********)"
    );
    assert_eq!(secret.expose(), "hunter2");
}

#[cfg(feature = "cli")]
#[test]
fn a_secret_passes_through_a_partial_with_its_value() {
    use crate::sources::CliSource;

    let partial = LoginPartial {
        password: Some(Secret::new("hunter2")),
    };

    let login = Config::new()
        .add_source(CliSource::new("cli", partial))
        .build::<LoginProv>()
        .unwrap();

    assert_eq!(login.password.value().expose(), "hunter2");
}

#[cfg(feature = "json")]
#[test]
fn errors_of_json_name_the_cause_but_not_the_secret() {
    use crate::sources::KeyValueSource;

    #[derive(serde::Deserialize, serde::Serialize, Clone, Default)]
    struct Host {
        token: Secret,
    }
    #[derive(serde::Deserialize, Clone, Default, Configurable)]
    struct Hosts {
        hosts: Vec<Host>,
    }

    let file = |json: &str| {
        let config = Config::new().add_json_str("app.json", json);
        config.build::<LoginProv>().err()
    };
    let row = |json: &str| {
        let rows = KeyValueSource::new("rows", [("hosts", json)]).with_json_values();
        Config::new().add_source(rows).build::<HostsProv>().err()
    };
    let rows = [
        (
            "wrong type",
            file(r#"{"password": 271828}"#),
            "expected a string",
        ),
        (
            "syntax error in the secret",
            file(r#"{"password": "271828\q"}"#),
            "invalid escape",
        ),
        (
            "syntax error in a row",
            row(r#"[{"token": "271828"}"#),
            "EOF while parsing",
        ),
    ];

    for (case, error, cause) in rows {
        let error = error.expect(case).to_string();
        assert!(error.contains(cause), "{case}: {error}");
        assert!(!error.contains("271828"), "{case}: {error}");
    }
}

#[test]
fn a_value_in_place_of_a_section_is_rejected_without_showing_it() {
    use crate::sources::KeyValueSource;

    #[derive(serde::Deserialize, Clone, Default, Configurable)]
    struct App {
        #[configurable(nested)]
        login: Login,
    }

    let rows = || KeyValueSource::new("rows", [("login", "271828")]);
    let sources = [
        ("row", Config::new().add_source(rows())),
        (
            "row with strict keys",
            Config::new().deny_unknown_keys().add_source(rows()),
        ),
        #[cfg(feature = "json")]
        (
            "row that can hold JSON",
            Config::new().add_source(rows().with_json_values()),
        ),
        #[cfg(feature = "json")]
        (
            "row that holds JSON text",
            Config::new().add_source(
                KeyValueSource::new("rows", [("login", "\"271828\"")]).with_json_values(),
            ),
        ),
        #[cfg(feature = "json")]
        (
            "JSON file",
            Config::new().add_json_str("app.json", r#"{"login": "271828"}"#),
        ),
        #[cfg(feature = "json")]
        (
            "number in a JSON file",
            Config::new().add_json_str("app.json", r#"{"login": 271828}"#),
        ),
        #[cfg(feature = "toml")]
        (
            "number in a TOML file",
            Config::new().add_toml_str("app.toml", "login = 271828"),
        ),
        #[cfg(feature = "toml")]
        (
            "TOML file",
            Config::new().add_toml_str("app.toml", "login = \"271828\""),
        ),
    ];

    for (case, config) in sources {
        let error = config.build::<AppProv>().err().expect(case).to_string();
        let expected = "expected a section (LoginPartial)";
        assert!(error.contains(expected), "{case}: {error}");
        assert!(!error.contains("271828"), "{case}: {error}");
    }
}
