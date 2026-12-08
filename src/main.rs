// Copyright (C) 2026 Khloe Camargo
// This program is free software: you can redistribute it and/or modify it under the terms of the GNU General Public License as published by the Free Software Foundation, either version 3 of the License, or (at your option) any later version.
//
// This program is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the GNU General Public License for more details.
//
// You should have received a copy of the GNU General Public License along with this program. If not, see <https://www.gnu.org/licenses/>.

use tokio::sync::mpsc;

mod presence_manager;
mod state_manager;
mod web_server;

#[tokio::main]
async fn main() {
    let app_id = std::env::var_os("DISCORD_APP_ID")
        .expect("couldn't find discord app id (export env var DISCORD_APP_ID)")
        .into_string()
        .expect("couldn't convert app id env var into string");

    let (heartbeat_tx, heartbeat_rx) = mpsc::channel::<web_server::Heartbeat>(64);
    let (tabrequest_tx, tabrequest_rx) = mpsc::channel::<state_manager::StateRequest>(4);

    let state_manager = state_manager::StateManager::new(heartbeat_rx, tabrequest_rx);
    let discord_manager = presence_manager::PresenceManager::new(app_id, tabrequest_tx);

    let web_server_task = web_server::start(heartbeat_tx);
    let state_manager_task = tokio::spawn(state_manager.run());
    let discord_manager_task = tokio::spawn(discord_manager.run());

    tokio::select! {
        exit = web_server_task => {
            match exit {
                Ok(_) => panic!("web server quit with Ok()?"),
                Err(err) => panic!("web server err'd with Err({err:?})"),
            }
        }

        exit = state_manager_task => {
            match exit {
                Ok(_) => panic!("state manager quit with Ok()?"),
                Err(err) => panic!("state manager err'd with Err({err:?})"),
            }
        }

        exit = discord_manager_task => {
            match exit {
                Ok(_) => panic!("discord presence manager quit with Ok()?"),
                Err(err) => panic!("discord presence manager err'd with Err({err:?})"),
            }
        }
    }
}
