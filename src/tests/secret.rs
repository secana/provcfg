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
    let build = |rows| Config::new().add_source(rows).build::<HostsProv>().err();
    let text = |value: &str| build(KeyValueSource::new("rows", [("hosts", value)]));
    let row =
        |value: &str| build(KeyValueSource::new("rows", [("hosts", value)]).with_json_values());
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
        (
            "text for a list",
            text(r#"[{"token": "271828"}]"#),
            "expected a sequence",
        ),
        (
            "JSON string for a list",
            row(r#""271828""#),
            "expected a sequence",
        ),
    ];

    for (case, error, cause) in rows {
        let error = error.expect(case).to_string();
        assert!(error.contains(cause), "{case}: {error}");
        assert!(!error.contains("271828"), "{case}: {error}");
    }
}
