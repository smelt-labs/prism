#[derive(Debug, Clone)]
pub struct Config {
    pub host: String,
    pub port: u16,
    pub database_url: String,
    pub app_secret: String,
}

impl Config {
    pub fn from_env() -> anyhow::Result<Self> {
        let host = std::env::var("PRISM_HOST").unwrap_or_else(|_| "0.0.0.0".to_string());
        let port = std::env::var("PRISM_PORT")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(3003);

        let database_url = std::env::var("DATABASE_URL")
            .unwrap_or_else(|_| "postgres://prism:prism@localhost:5432/prism".to_string());

        let app_secret = match std::env::var("PRISM_APP_SECRET") {
            Ok(s) if !s.is_empty() => s,
            _ => {
                use rand::Rng;
                let bytes: [u8; 32] = rand::thread_rng().gen();
                bytes.iter().map(|b| format!("{:02x}", b)).collect()
            }
        };

        Ok(Self {
            host,
            port,
            database_url,
            app_secret,
        })
    }
}
