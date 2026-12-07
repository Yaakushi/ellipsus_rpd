// Copyright (C) 2026 Khloe Camargo
// This program is free software: you can redistribute it and/or modify it under the terms of the GNU General Public License as published by the Free Software Foundation, either version 3 of the License, or (at your option) any later version.
//
// This program is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the GNU General Public License for more details.
//
// You should have received a copy of the GNU General Public License along with this program. If not, see <https://www.gnu.org/licenses/>.

use std::{io, path::Path};

use tokio::io::Result;
use tokio::net::UnixStream;

use crate::transport::DiscordIpc;

pub(crate) struct UnixTransport {}

impl UnixTransport {
    async fn connect_to_socket(directory: String) -> io::Result<UnixStream> {
        for i in 0..10 {
            let path_string = format!("{directory}/discord-ipc-{i}");
            let path = Path::new(&path_string);

            match UnixStream::connect(path).await {
                Ok(socket) => return Ok(socket),
                Err(_) => continue,
            }
        }

        Err(io::Error::new(
            io::ErrorKind::NotFound,
            "Unix socket not found in directory",
        ))
    }
}

impl DiscordIpc for UnixTransport {
    type DiscordIpcStream = UnixStream;

    // discord-ipc-{n} at (in order):
    // `XDG_RUNTIME_DIR`
    // `TMPDIR`
    // `TMP`
    // `TEMP`
    // /tmp/
    async fn find_socket() -> Result<Self::DiscordIpcStream> {
        for directory_env_var in ["XDG_RUNTIME_DIR", "TMPDIR", "TMP", "TEMP"] {
            if let Ok(path) = std::env::var(directory_env_var)
                && let Ok(socket) = Self::connect_to_socket(path).await
            {
                return Ok(socket);
            }
        }

        if let Ok(socket) = Self::connect_to_socket("/tmp/".to_owned()).await {
            return Ok(socket);
        }

        Err(io::Error::new(
            io::ErrorKind::NotFound,
            "Unix socket not present",
        ))
    }
}
