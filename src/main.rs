#![allow(dead_code)]

mod config;
mod net;

fn main() {
    let config = config::Config::load("config.toml").expect("Failed to load config");
    println!("Loaded config: {:?}", config);
}
