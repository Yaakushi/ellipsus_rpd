// Copyright (C) 2026 Khloe Camargo
// This program is free software: you can redistribute it and/or modify it under the terms of the GNU General Public License as published by the Free Software Foundation, either version 3 of the License, or (at your option) any later version.
//
// This program is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the GNU General Public License for more details.
//
// You should have received a copy of the GNU General Public License along with this program. If not, see <https://www.gnu.org/licenses/>.

use std::fmt::Display;

use axum::{Json, Router, extract::State, http::StatusCode, routing::post};
use serde::Deserialize;
use tokio::{net::TcpListener, sync::mpsc::Sender};

use crate::config;

#[derive(Debug, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Heartbeat {
    pub tab_id: String,
    pub document_id: Option<String>,
    pub chapter: Option<String>,
    pub folder_name: Option<String>,
    pub word_count: Option<u32>,
    pub last_focused: u64,
}

impl Display for Heartbeat {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.document_id.is_none() {
            write!(f, "Heartbeat({}): No document open.", self.tab_id)
        } else {
            write!(
                f,
                "Heartbeat({}): {}/{} ({} words)",
                self.tab_id,
                self.folder_name.as_deref().unwrap_or("<no folder>"),
                self.chapter.as_deref().unwrap_or("<no chapter>"),
                self.word_count
                    .map(|n| n.to_string())
                    .as_deref()
                    .unwrap_or("<no word count>")
            )
        }
    }
}

pub fn start(
    config: config::WebServerConfig,
    mpsc_sender: Sender<Heartbeat>,
) -> tokio::task::JoinHandle<()> {
    let app = Router::new()
        .route("/heartbeat", post(post_heartbeat))
        .with_state(mpsc_sender);

    tokio::spawn(async move {
        let address = config.address;
        let port = config.port;

        let listener = TcpListener::bind((address, port))
            .await
            .unwrap_or_else(|e| panic!("couldn't bind to {address}:{port}: {e}"));

        tracing::info!("listening on {address}:{port}");

        axum::serve(listener, app).await.unwrap();
    })
}

async fn post_heartbeat(
    State(sender): State<Sender<Heartbeat>>,
    Json(payload): Json<Heartbeat>,
) -> StatusCode {
    match sender.try_send(payload) {
        Ok(()) => StatusCode::NO_CONTENT,
        Err(_) => StatusCode::SERVICE_UNAVAILABLE,
    }
}
