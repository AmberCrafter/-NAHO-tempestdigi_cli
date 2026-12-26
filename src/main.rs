mod cli;
mod config;
mod seesion;

use serde_json::{Value, json};
use std::collections::HashMap;

use config::Config;
use seesion::Session;

use crate::cli::{Cli, Mode};

const PATH_CONFIG: &'static str = "./config/config.toml";

fn main() {
    let cli = Cli::new();
    let mut config = Config::new(PATH_CONFIG);

    match cli.mode {
        Mode::Init => {
            println!("Setup account and password first.");
        },
        Mode::Add => {
            let session = Session::new(config).expect("Connect server failure.");
            let data: HashMap<String, Value> =
                serde_json::from_str(&cli.data.expect("Missing data."))
                    .expect("Unexpect data format. Only support JSON.");

            let url = format!(
                "{}/{}",
                session.config.tempestdigi.url_base, session.config.tempestdigi.url_weather_auto
            );
            session
                .client
                .post(&url)
                .json(&data)
                .send()
                .expect("Fail sending data to server.");
        }
        Mode::Update => {
            let session = Session::new(config).expect("Connect server failure.");
            let id = cli.id.expect("Missing data: id.");
            let mut data: HashMap<String, Value> =
                serde_json::from_str(&cli.data.expect("Missing data."))
                    .expect("Unexpect data format. Only support JSON.");
            data.insert("id".to_string(), json!(id));

            let url = format!(
                "{}/{}",
                session.config.tempestdigi.url_base, session.config.tempestdigi.url_weather_auto
            );
            session
                .client
                .put(&url)
                .json(&data)
                .send()
                .expect("Fail sending data to server.");
        }
        Mode::Remove => {
            let session = Session::new(config).expect("Connect server failure.");
            let id = cli.id.expect("Missing data: id.");

            let url = format!(
                "{}/{}",
                session.config.tempestdigi.url_base, session.config.tempestdigi.url_weather_auto
            );
            session
                .client
                .delete(&url)
                .query(&[("id", &format!("{}", id))])
                .send()
                .expect("Fail sending data to server.");
        }
        Mode::Config => {
            config.tempestdigi.account = cli.account.expect("Missing account.");
            config.tempestdigi.password = cli.password.expect("Missing password.");
            config.save(PATH_CONFIG).expect("Save config failure.");
        }
    }
}
