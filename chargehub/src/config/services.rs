use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Sentry {
    #[env("SENTRY_DSN")]
    pub dsn: Option<String>,
}

/// Le CSMS Codetics (crate `codetics-ocpp-service`) qui parle OCPP aux bornes.
#[derive(Debug, Clone, Section)]
pub struct Csms {
    /// URL de l'API HTTP interne du CSMS.
    #[env("CSMS_URL", default = "http://127.0.0.1:8080/api/v1")]
    pub url: String,

    /// Jeton Bearer attendu par l'API du CSMS (`API_TOKEN`).
    #[env("CSMS_TOKEN", default = "chargehub-dev-token")]
    pub token: String,
}
