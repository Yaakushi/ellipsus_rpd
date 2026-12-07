// Copyright (C) 2026 Khloe Camargo
// This program is free software: you can redistribute it and/or modify it under the terms of the GNU General Public License as published by the Free Software Foundation, either version 3 of the License, or (at your option) any later version.
//
// This program is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the GNU General Public License for more details.
//
// You should have received a copy of the GNU General Public License along with this program. If not, see <https://www.gnu.org/licenses/>.

use std::time::Duration;

use tokio::{
    sync::{mpsc::Sender, oneshot},
    time::interval,
};

use crate::state_manager;

pub struct PresenceManager {
    staterequest_transmitter: Sender<state_manager::StateRequest>,
}

impl PresenceManager {
    pub fn new(staterequest_transmitter: Sender<state_manager::StateRequest>) -> Self {
        Self {
            staterequest_transmitter,
        }
    }

    pub async fn run(self) {
        let mut update_discord_timer = interval(Duration::from_secs(15));

        loop {
            update_discord_timer.tick().await;

            let (request_tx, request_rx) = oneshot::channel();

            let request = state_manager::StateRequest::GetActiveTab { resp: request_tx };

            self.staterequest_transmitter
                .send(request)
                .await
                .expect("state request mpsc gone?");

            let response = request_rx.await.unwrap_or_default();
        }
    }
}
