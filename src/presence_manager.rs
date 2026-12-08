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
    app_id: String,
}

impl PresenceManager {
    pub fn new(
        app_id: String,
        staterequest_transmitter: Sender<state_manager::StateRequest>,
    ) -> Self {
        Self {
            staterequest_transmitter,
            app_id,
        }
    }

    fn get_word_count_string(word_count: Option<u32>) -> String {
        if let Some(mut word_count) = word_count {
            let mut formatted_word_count = if word_count > 999 {
                format!("{:03}", (word_count % 1000))
            } else {
                format!("{}", (word_count % 1000))
            };
            word_count /= 1000;

            while word_count > 0 {
                if word_count > 999 {
                    formatted_word_count =
                        format!("{:03},{}", word_count % 1000, formatted_word_count);
                } else {
                    formatted_word_count =
                        format!("{},{}", word_count % 1000, formatted_word_count);
                }
                word_count /= 1000;
            }
            format!(" — {} words", formatted_word_count)
        } else {
            "".to_owned()
        }
    }

    pub async fn run(self) {
        let mut update_discord_timer = interval(Duration::from_secs(15));

        let mut client = foxy_discord_rich_presence::client::Client::new(self.app_id)
            .await
            .expect("Couldn't create IPC client");

        loop {
            update_discord_timer.tick().await;

            let (request_tx, request_rx) = oneshot::channel();

            let request = state_manager::StateRequest::GetActiveTab { resp: request_tx };

            self.staterequest_transmitter
                .send(request)
                .await
                .expect("state request mpsc gone?");

            let response = request_rx.await.unwrap_or_default();

            if let Some(tab) = response {
                let payload = Some(
                    foxy_discord_rich_presence::client::ActivityObject::new()
                        .with_name("Ellipsus".to_owned())
                        .with_details(
                            Some(format!(
                                "Writing {}",
                                tab.heartbeat.folder_name.unwrap_or("a story".to_owned())
                            )),
                            None,
                        )
                        .with_state(
                            Some(
                                tab.heartbeat
                                    .chapter
                                    .unwrap_or("Unknown chapter".to_owned())
                                    + &Self::get_word_count_string(tab.heartbeat.word_count),
                            ),
                            None,
                        )
                        .with_timestamps(tab.created_at, None),
                );

                if let Err(err) = client.send_rich_presence_update(payload).await {
                    eprintln!("couldn't set activity: {err:#?}");
                }
            } else {
                if let Err(err) = client.send_rich_presence_update(None).await {
                    eprintln!("couldn't set activity: {err:#?}");
                }
            }
        }
    }
}
