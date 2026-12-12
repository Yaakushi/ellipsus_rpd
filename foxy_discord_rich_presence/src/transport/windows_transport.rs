// Copyright (C) 2026 Khloe Camargo
// This program is free software: you can redistribute it and/or modify it under the terms of the GNU General Public License as published by the Free Software Foundation, either version 3 of the License, or (at your option) any later version.
//
// This program is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the GNU General Public License for more details.
//
// You should have received a copy of the GNU General Public License along with this program. If not, see <https://www.gnu.org/licenses/>.

use std::time::Duration;

use tokio::{io, net::windows::named_pipe::ClientOptions};

pub(crate) type Stream = tokio::net::windows::named_pipe::NamedPipeClient;

pub(crate) async fn connect() -> io::Result<Stream> {
    for i in 0..10 {
        let mut attempts = 0;
        let path = r"\\?\pipe\discord-ipc-".to_owned() + &i.to_string();
        loop {
            match ClientOptions::new().open(&path) {
                Ok(client) => return Ok(client),
                Err(e) if e.raw_os_error() == Some(231) => {
                    tokio::time::sleep(Duration::from_millis(500)).await;
                }
                Err(e) => {
                    tracing::debug!("couldn't connect to {path}: {e}");
                    break;
                }
            }

            attempts += 1;
            if attempts >= 4 {
                tracing::debug!("couldn't connect to {path}: socket busy after 4 attempts");
                break;
            }
        }
    }

    Err(io::Error::new(
        io::ErrorKind::NotFound,
        "Discord IPC named pipe not found",
    ))
}
