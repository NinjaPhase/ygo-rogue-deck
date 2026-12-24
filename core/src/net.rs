//! HTTPS for the telemetry uploads and the updater: ureq with rustls on
//! ring (see Cargo.toml).

use std::time::Duration;

/// An agent. `global`: the most a whole call may take (small requests);
/// `per_read`: the most one read may wait (downloads, which take as long
/// as they take but mustn't hang).
///
/// ring's provider is deprecated only for lacking post-quantum key
/// exchange, which neither needs.
#[allow(deprecated)]
pub fn agent(global: Option<Duration>, per_read: Option<Duration>) -> ureq::Agent {
    let tls = ureq::tls::TlsConfig::builder()
        .unversioned_rustls_crypto_provider(std::sync::Arc::new(rustls::crypto::ring::default_provider()))
        .build();
    ureq::Agent::config_builder()
        .timeout_global(global)
        .timeout_connect(Some(Duration::from_secs(10)))
        .timeout_per_read(per_read)
        .tls_config(tls)
        .build()
        .into()
}

/// The same TLS for a plain socket (`log::live`'s).
#[cfg(feature = "upload")]
#[allow(deprecated)]
pub fn tls() -> std::sync::Arc<rustls::ClientConfig> {
    let roots = rustls::RootCertStore { roots: webpki_roots::TLS_SERVER_ROOTS.to_vec() };
    let config = rustls::ClientConfig::builder_with_provider(std::sync::Arc::new(rustls::crypto::ring::default_provider()))
        .with_safe_default_protocol_versions()
        .expect("ring has every version's ciphers")
        .with_root_certificates(roots)
        .with_no_client_auth();
    std::sync::Arc::new(config)
}
