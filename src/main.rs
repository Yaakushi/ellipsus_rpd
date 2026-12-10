// Copyright (C) 2026 Khloe Camargo
// This program is free software: you can redistribute it and/or modify it under the terms of the GNU General Public License as published by the Free Software Foundation, either version 3 of the License, or (at your option) any later version.
//
// This program is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the GNU General Public License for more details.
//
// You should have received a copy of the GNU General Public License along with this program. If not, see <https://www.gnu.org/licenses/>.

use std::{
    io::{self, IsTerminal, Write},
    process::exit,
};

use tokio::sync::mpsc;

mod config;
mod presence_manager;
mod state_manager;
mod web_server;

#[tokio::main]
async fn main() {
    let is_not_windows = cfg!(not(windows));

    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or("info,foxy_discord_rich_presence=info".into()),
        )
        // Disabling ANSI escape characters for pipes and for windows, since powershell
        // and cmd seem to not like them...
        .with_ansi(is_not_windows && io::stdout().is_terminal())
        // TODO: Use local time instead of zulu.
        .init();

    let config::Config {
        discord: discord_config,
        web_server: web_server_config,
        rich_presence: rich_presence_config,
    } = match config::parse_config() {
        Ok(config) => config,
        Err(err) => {
            if let Some(app_id_err) = err.downcast_ref::<config::DiscordAppIdNotFoundError>() {
                eprintln!("{app_id_err}\n");
            } else {
                eprintln!("Error while parsing config:\n{err}\n");
            }

            // "Pause" the console since those errors are important.
            eprint!("Press Enter to continue...");
            let _ = io::stderr().flush();
            let _ = io::stdin().read_line(&mut String::new());

            exit(1);
        }
    };

    let (heartbeat_tx, heartbeat_rx) = mpsc::channel::<web_server::Heartbeat>(64);
    let (tabrequest_tx, tabrequest_rx) = mpsc::channel::<state_manager::StateRequest>(4);

    let state_manager = state_manager::StateManager::new(heartbeat_rx, tabrequest_rx);
    let discord_manager =
        presence_manager::PresenceManager::new(discord_config, rich_presence_config, tabrequest_tx);

    let web_server_task = web_server::start(web_server_config, heartbeat_tx);
    let state_manager_task = tokio::spawn(state_manager.run());
    let discord_manager_task = tokio::spawn(discord_manager.run());

    tokio::select! {
        res = web_server_task => {
            match res {
                Ok(_) => panic!("web server quit with Ok()?"),
                Err(err) => panic!("web server err'd with Err({err:?})"),
            }
        }

        res = state_manager_task => {
            match res {
                Ok(_) => panic!("state manager quit with Ok()?"),
                Err(err) => panic!("state manager err'd with Err({err:?})"),
            }
        }

        res = discord_manager_task => {
            match res {
                Ok(_) => panic!("discord presence manager quit with Ok()?"),
                Err(err) => panic!("discord presence manager err'd with Err({err:?})"),
            }
        }
    }
}
