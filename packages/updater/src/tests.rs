use super::*;

#[test]
fn defaults_and_endpoint_policy() {
    assert!(source(None, None).unwrap().is_none());
    assert!(source(Some("https://example.invalid/manifest"), None).is_err());
    assert!(source(None, Some("invalid-key")).is_err());
    assert!(source(Some("https://example.invalid/manifest"), Some("invalid-key")).is_err());
    for uri in [
        "http://example.invalid/",
        "https://user@example.invalid/update",
        "https://example.invalid/#fragment",
        "file:///installer.exe",
    ] {
        assert!(!allowed(&Url::parse(uri).unwrap()));
    }
}

#[test]
#[ignore = "Use test_feed.py to create a one-time local TLS feed and key pair"]
fn local_signed_update() {
    let mut context = tauri::test::mock_context(tauri::test::noop_assets());
    context.package_info_mut().version = "0.0.1".parse().unwrap();
    context.config_mut().plugins.0.insert(
        "updater".into(),
        json!({"pubkey":"","requireSignedVersion":true}),
    );
    let app = tauri::test::mock_builder()
        .plugin(plugin())
        .build(context)
        .unwrap();
    let url = std::env::var("WB_TEST_SOURCE").unwrap();
    let key = std::env::var("WB_TEST_KEY").unwrap();
    let crt = std::fs::read(std::env::var("WB_TEST_CA").unwrap()).unwrap();
    let version = std::env::var("WB_TEST_VERSION").unwrap();
    let installer = std::fs::read(std::env::var("WB_TEST_INSTALLER").unwrap()).unwrap();
    let feed = |name: &str| {
        let mut src = source(Some(&format!("{url}/{name}.json")), Some(&key))
            .unwrap()
            .unwrap();
        assert_eq!(src.endpoint.host_str(), Some("127.0.0.1"));
        src.local_ca = Some(reqwest::Certificate::from_pem(&crt).unwrap());
        src
    };
    let handle = app.handle();
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let mut untrusted = feed("valid");
        untrusted.local_ca = None;
        assert!(untrusted.query(handle).await.is_err());
        println!("Unknown local TLS authority rejected");
        let source = feed("valid");
        assert!(source.fetch(handle, "bad-version").await.is_err());
        let verified = source.fetch(handle, &version).await.unwrap();
        assert_eq!(verified.bytes, installer);
        println!(
            "Verified {} bytes from local TLS feed for {}",
            verified.bytes.len(),
            verified.update.version
        );
        assert!(verify(&key, &verified.update.signature, &installer, "9.9.9").is_err());
        assert!(feed("old").query(handle).await.unwrap().is_none());
        assert!(feed("moved").query(handle).await.is_err());
        for (test, expected, msg) in [
            ("corrupt", version.as_str(), "Invalid installer signature"),
            ("wrong-key", version.as_str(), "Invalid installer signature"),
            (
                "unsigned-version",
                version.as_str(),
                "Installer version not authenticated",
            ),
            (
                "false-version",
                "9.9.9",
                "Installer version not authenticated",
            ),
        ] {
            let err = feed(test)
                .fetch(handle, expected)
                .await
                .err()
                .expect("Unexpectedly passed signature verification");
            println!("{test} rejected: {err}");
            assert_eq!(err, msg);
        }
    });
}
