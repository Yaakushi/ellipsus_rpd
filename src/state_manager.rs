// Copyright (C) 2026 Khloe Camargo
// This program is free software: you can redistribute it and/or modify it under the terms of the GNU General Public License as published by the Free Software Foundation, either version 3 of the License, or (at your option) any later version.
//
// This program is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the GNU General Public License for more details.
//
// You should have received a copy of the GNU General Public License along with this program. If not, see <https://www.gnu.org/licenses/>.

use std::{
    collections::HashMap,
    fmt::Display,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use tokio::{
    sync::{mpsc::Receiver, oneshot},
    time::{Instant, interval},
};

use crate::web_server;

const MAX_INACTIVITY_TIME: Duration = Duration::from_secs(60);

pub enum StateRequest {
    GetActiveTab {
        resp: oneshot::Sender<Option<EllipsusTab>>,
    },
}

type CreatedTimestamp = u64;

#[derive(Debug, Clone)]
pub struct EllipsusTab {
    pub heartbeat: web_server::Heartbeat,
    pub last_updated_at: Instant,
    pub created_at: Option<CreatedTimestamp>,
}

impl Display for EllipsusTab {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.heartbeat)
    }
}

pub struct StateManager {
    heartbeat_receiver: Receiver<web_server::Heartbeat>,
    staterequest_receiver: Receiver<StateRequest>,
    state: HashMap<String, EllipsusTab>,
}

impl StateManager {
    pub fn new(
        heartbeat_receiver: Receiver<web_server::Heartbeat>,
        staterequest_receiver: Receiver<StateRequest>,
    ) -> Self {
        Self {
            heartbeat_receiver,
            staterequest_receiver,
            state: HashMap::new(),
        }
    }

    pub async fn run(mut self) {
        let mut cleanup = interval(Duration::from_secs(15));

        loop {
            tokio::select! {
                heartbeat = self.heartbeat_receiver.recv() => {
                    let heartbeat = heartbeat.expect("heartbeat channel closed");

                    let tab_id = heartbeat.tab_id.clone();

                    let created_at = if let Some(current_tab) = self.state.get(&tab_id) {
                        if heartbeat.document_id != current_tab.heartbeat.document_id {
                            tracing::debug!("heartbeat updated existing tab: {heartbeat}");
                        } else {
                            tracing::trace!("heartbeat from existing tab: {heartbeat}");
                        }

                        current_tab.created_at
                    } else {
                        tracing::debug!("new tab heartbeat received: {heartbeat}");

                        SystemTime::now()
                            .duration_since(UNIX_EPOCH)
                            .ok()
                            .map(|duration| duration.as_secs())
                    };

                    let ellipsus_tab = EllipsusTab {
                        heartbeat,
                        last_updated_at: Instant::now(),
                        created_at,
                    };

                    self.state.insert(tab_id, ellipsus_tab);
                }

                request = self.staterequest_receiver.recv() => {
                    match request.expect("state request channel closed") {
                        StateRequest::GetActiveTab { resp } => {
                            let _ = resp.send(self.get_active_tab());
                        }
                    }
                }

                _ = cleanup.tick() => {
                    self.cleanup();
                }
            }
        }
    }

    fn get_active_tab(&self) -> Option<EllipsusTab> {
        self.state
            .values()
            .filter(|tab| tab.heartbeat.document_id.is_some())
            .max_by_key(|tab| tab.heartbeat.last_focused)
            .cloned()
    }

    fn cleanup(&mut self) {
        self.state.retain(|_, value| {
            let alive = value.last_updated_at.elapsed() < MAX_INACTIVITY_TIME;

            if !alive {
                tracing::debug!("removing tab {value}.");
            }

            alive
        });
    }
}
