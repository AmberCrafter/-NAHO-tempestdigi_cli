use clap::{Parser, ValueEnum};

#[derive(ValueEnum, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Init,
    Add,
    Update,
    Remove,
    Config,
}

#[derive(Parser)]
pub struct Cli {
    #[arg(value_enum, default_value_t = Mode::Add)]
    pub mode: Mode,
    #[arg(long, required_if_eq("mode", "config"))]
    pub account: Option<String>,
    #[arg(long, required_if_eq("mode", "config"))]
    pub password: Option<String>,
    #[arg(long, required_if_eq("mode", "add"), required_if_eq("mode", "update"), required_unless_present = "mode")]
    pub data: Option<String>,
    #[arg(long, required_if_eq("mode", "update"), required_if_eq("mode", "remove"))]
    pub id: Option<i32>,
}

impl Cli {
    pub fn new() -> Cli {
        let cli = Cli::parse();
        cli
    }
}