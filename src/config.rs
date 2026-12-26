use serde::{Deserialize, Serialize};
use std::{
    error::Error,
    fs::File,
    io::{BufReader, BufWriter, Read, Write},
};

#[derive(Deserialize, Serialize)]
pub struct ConfigTempest {
    pub account: String,
    pub password: String,
    pub url_base: String,
    pub url_login: String,
    pub url_weather_auto: String,
}

#[derive(Deserialize, Serialize)]
pub struct ConfigSystem {
    pub path_cookie: String,
}

#[derive(Deserialize, Serialize)]
pub struct Config {
    pub tempestdigi: ConfigTempest,
    pub system: ConfigSystem,
}

impl Config {
    fn init(path: &str) -> Result<(), Box<dyn Error + 'static>> {
        let default_config: Config = Config {
            tempestdigi: ConfigTempest {
                account: "".to_string(),
                password: "".to_string(),
                url_base: "https://meteo.local2.tempestdigi.com".to_string(),
                url_login: "api/Account/login".to_string(),
                url_weather_auto: "api/weather/auto".to_string(),
            },
            system: ConfigSystem {
                path_cookie: "./config/cookie.json".to_string(),
            },
        };

        let path = std::path::Path::new(path);
        let folder = path.parent().unwrap();
        if !folder.exists() {
            std::fs::create_dir_all(folder).unwrap();
        }

        if !path.exists() {
            let file = File::create(path)?;
            let mut writer = BufWriter::new(file);
            let buf = toml::to_string_pretty(&default_config)?;
            writer.write_all(buf.as_bytes())?;
        }

        Ok(())
    }

    pub fn new(path: &str) -> Config {
        Self::init(path).unwrap();

        let file = File::open(path).unwrap();
        let mut reader = BufReader::new(file);
        let mut buf = String::new();
        reader.read_to_string(&mut buf).unwrap();
        let config: Config = toml::from_str(&buf).unwrap();

        config
    }

    pub fn save(&self, path: &str) -> Result<(), Box<dyn Error>> {
        let file = File::create(path)?;
        let mut writer = BufWriter::new(file);
        let buf = toml::to_string_pretty(self)?;
        writer.write_all(buf.as_bytes())?;
        Ok(())
    }
}
