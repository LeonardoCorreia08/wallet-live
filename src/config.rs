use color_eyre::eyre::{Result, bail};
use std::env;

#[derive(Debug, Clone)]
pub struct Config {
    pub database_url: String,
    pub jwt_secret: String,
    pub cookie_secret: Vec<u8>,
    pub server_addr: String,
}

impl Config {
    pub fn from_env() -> Result<Self> {
        dotenvy::dotenv().ok();

        let database_url = env::var("DATABASE_URL")
            .map_err(|_| color_eyre::eyre::eyre!("DATABASE_URL não definida no .env"))?;
        let jwt_secret = env::var("JWT_SECRET")
            .map_err(|_| color_eyre::eyre::eyre!("JWT_SECRET não definida no .env"))?;
        let cookie_secret_str = env::var("COOKIE_SECRET")
            .map_err(|_| color_eyre::eyre::eyre!("COOKIE_SECRET não definida no .env"))?;

        if cookie_secret_str.len() < 64 {
            bail!("COOKIE_SECRET precisa ter pelo menos 64 bytes para o SignedCookieJar");
        }

        let server_addr = env::var("SERVER_ADDR").unwrap_or_else(|_| "127.0.0.1:3000".to_string());

        Ok(Self {
            database_url,
            jwt_secret,
            cookie_secret: cookie_secret_str.into_bytes(),
            server_addr,
        })
    }
}