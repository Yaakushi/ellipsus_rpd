// Copyright (C) 2026 Khloe Camargo
// This program is free software: you can redistribute it and/or modify it under the terms of the GNU General Public License as published by the Free Software Foundation, either version 3 of the License, or (at your option) any later version.
//
// This program is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the GNU General Public License for more details.
//
// You should have received a copy of the GNU General Public License along with this program. If not, see <https://www.gnu.org/licenses/>.

use std::{
    error::Error,
    fmt::Display,
    fs,
    net::{IpAddr, Ipv4Addr},
    path::PathBuf,
};

use serde::Deserialize;

const DEFAULT_CONFIG: &str = include_str!("../config.toml.example");

pub fn parse_config() -> Result<Config, Box<dyn std::error::Error>> {
    let config_path = dirs::config_dir()
        .ok_or("Could not determine config directory")?
        .join("ellipsus-rpd")
        .join("config.toml");

    let contents = match fs::read_to_string(&config_path) {
        Ok(contents) => contents,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            if let Some(parent) = config_path.parent() {
                fs::create_dir_all(parent)?;
            }

            fs::write(&config_path, DEFAULT_CONFIG)?;

            return Err(Box::new(DiscordAppIdNotFoundError {
                path: config_path,
                first_run: true,
            }));
        }
        Err(e) => return Err(format!("Couldn't read {config_path:?}: {e}").into()),
    };

    let config: Config = toml::from_str(&contents)?;

    if config
        .discord
        .application_id
        .is_none_or(|app_id| app_id == 0)
    {
        return Err(Box::new(DiscordAppIdNotFoundError {
            path: config_path,
            first_run: false,
        }));
    }

    Ok(config)
}

#[derive(Debug)]
pub struct DiscordAppIdNotFoundError {
    path: PathBuf,
    first_run: bool,
}

impl Display for DiscordAppIdNotFoundError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.first_run {
            true => {
                write!(
                    f,
                    "Created a config file at {:?}. Set your Discord application ID in it, then run again.",
                    self.path
                )
            }
            false => {
                write!(
                    f,
                    "No valid Discord application ID found in {:?}. Set `application_id` under [discord].",
                    self.path
                )
            }
        }
    }
}

impl Error for DiscordAppIdNotFoundError {}

#[derive(Debug, Deserialize, Default)]
#[cfg_attr(test, derive(serde::Serialize))]
pub struct Config {
    #[serde(default)]
    pub discord: DiscordConfig,
    #[serde(default)]
    pub web_server: WebServerConfig,
    #[serde(default)]
    pub rich_presence: RichPresenceConfig,
}

#[derive(Debug, Deserialize, Default, PartialEq)]
#[cfg_attr(test, derive(serde::Serialize))]
pub struct DiscordConfig {
    #[serde(default)]
    pub application_id: Option<u64>,
}

#[derive(Debug, Deserialize, PartialEq)]
#[cfg_attr(test, derive(serde::Serialize))]
pub struct WebServerConfig {
    #[serde(default = "default_address")]
    pub address: IpAddr,
    #[serde(default = "default_port")]
    pub port: u16,
}

#[derive(Debug, Deserialize, PartialEq)]
#[cfg_attr(test, derive(serde::Serialize))]
pub struct RichPresenceConfig {
    #[serde(default = "default_app_name")]
    pub app_name: String,
    #[serde(default = "default_details_string")]
    pub details_string: String,
    #[serde(default = "default_state_string")]
    pub state_string: String,
    #[serde(default = "default_missing_chapter_string")]
    pub missing_chapter_string: String,
    #[serde(default = "default_missing_folder_string")]
    pub missing_folder_string: String,
}

impl Default for WebServerConfig {
    fn default() -> Self {
        Self {
            address: default_address(),
            port: default_port(),
        }
    }
}

impl Default for RichPresenceConfig {
    fn default() -> Self {
        Self {
            app_name: default_app_name(),
            details_string: default_details_string(),
            state_string: default_state_string(),
            missing_chapter_string: default_missing_chapter_string(),
            missing_folder_string: default_missing_folder_string(),
        }
    }
}

#[rustfmt::skip]
fn default_missing_folder_string() -> String { String::from("a story") }

#[rustfmt::skip]
fn default_missing_chapter_string() -> String { String::from("Unknown chapter") }

#[rustfmt::skip]
fn default_app_name() -> String { String::from("Ellipsus") }

#[rustfmt::skip]
fn default_state_string() -> String { String::from("{chapter} — {word_count} words") }

#[rustfmt::skip]
fn default_details_string() -> String { String::from("Writing {folder_name}") }

#[rustfmt::skip]
const fn default_address() -> IpAddr { IpAddr::V4(Ipv4Addr::LOCALHOST) }

#[rustfmt::skip]
const fn default_port() -> u16 { 1969 }

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    #[test]
    fn example_matches_defaults() {
        let example: toml::Table = toml::from_str(DEFAULT_CONFIG).unwrap();
        let defaults = toml::Table::try_from(Config::default()).unwrap();

        assert_eq!(
            example, defaults,
            "config.toml.example is out of sync. \
            Did you add/change/remove a config setting?"
        );
    }
}
