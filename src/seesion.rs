use std::error::Error;
use std::fmt::Display;
use std::fs::File;
use std::io::BufWriter;
use std::sync::Arc;
use std::time::Duration;
use std::write;
use std::{collections::HashMap, io::BufReader};

use reqwest::StatusCode;
use reqwest::blocking::Client;
use reqwest_cookie_store::{CookieStore, CookieStoreMutex};

use crate::config::Config;

pub struct Session {
    pub config: Config,
    cookie_store: Arc<CookieStoreMutex>,
    pub client: Client,
}

#[derive(Debug, Clone, Copy)]
pub enum SessionError {
    ClientError,    // 4xx
    NotFound,       // 404
    ServerError,    // 5xx
}
impl Display for SessionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SessionError::ClientError => write!(f, "4xx - Client Error"),
            SessionError::NotFound => write!(f, "404 - Not Found"),
            SessionError::ServerError => write!(f, "5xx - Server Error"),
        }
    }
}

impl Error for SessionError {}

impl Session {
    fn do_login(&mut self) -> Result<(), Box<dyn Error>> {
        let user = &self.config.tempestdigi.account;
        let passwd = &self.config.tempestdigi.password;
        let url = format!(
            "{}/{}",
            &self.config.tempestdigi.url_base, &self.config.tempestdigi.url_login
        );
        let path_cookie = &self.config.system.path_cookie;

        let mut paras = HashMap::new();
        paras.insert("account", user);
        paras.insert("password", passwd);

        // login
        let res = self
            .client
            .post(url)
            .json(&paras)
            .timeout(Duration::from_secs(5))
            .send()?;

        match res.status() {
            StatusCode::NOT_FOUND => return Err(Box::new(SessionError::NotFound)),
            _ => {}
        }

        // save cookie
        {
            let mut writer = BufWriter::new(File::create(path_cookie)?);
            let cookie_store = self.cookie_store.clone();
            let store = cookie_store.lock().unwrap();
            serde_json::to_writer_pretty(&mut writer, &*store)?;
        }

        Ok(())
    }

    fn check_do_login(&mut self) -> Result<(), Box<dyn Error>> {
        {
            let cookie_store = self.cookie_store.clone();
            let cookie = cookie_store.lock().unwrap();
    
            let res = cookie.get("meteo.local2.tempestdigi.com", "/", ".AspNetCore.Cookies");
            if res.is_some() {
                return Ok(());
            }
        }
        let _ = self.do_login()?;
        Ok(())
    }

    fn check_config(config: &Config) -> Result<(), Box<dyn Error>> {
        if config.tempestdigi.account.is_empty() {
            Err(format!("Invalid account.").into())
        } else if config.tempestdigi.password.is_empty() {
            Err(format!("Invalid password.").into())
        } else {
            Ok(())
        }
    }

    pub fn new(config: Config) -> Result<Session, Box<dyn Error>> {
        Self::check_config(&config)?;

        let cookie_store = if let Ok(file) = File::open(&config.system.path_cookie) {
            let reader = BufReader::new(file);
            serde_json::from_reader(reader).unwrap_or_else(|_| CookieStore::new())
        } else {
            CookieStore::new()
        };
        let cookie_store = Arc::new(CookieStoreMutex::new(cookie_store));
        // println!("{cookie_store:?}");

        let client = reqwest::blocking::Client::builder()
            .cookie_provider(Arc::clone(&cookie_store))
            .build()?;

        let mut seesion = Session {
            config,
            cookie_store,
            client,
        };

        // login
        let _ = seesion.check_do_login()?;

        Ok(seesion)
    }
}
