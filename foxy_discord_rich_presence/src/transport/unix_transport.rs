// Copyright (C) 2026 Khloe Camargo
// This program is free software: you can redistribute it and/or modify it under the terms of the GNU General Public License as published by the Free Software Foundation, either version 3 of the License, or (at your option) any later version.
//
// This program is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the GNU General Public License for more details.
//
// You should have received a copy of the GNU General Public License along with this program. If not, see <https://www.gnu.org/licenses/>.

use std::path::{Path, PathBuf};

use tokio::io;
use tokio::net::UnixStream;

pub(crate) type Stream = tokio::net::UnixStream;

pub(crate) async fn connect() -> io::Result<Stream> {
    let dirs = ["XDG_RUNTIME_DIR", "TMPDIR", "TMP", "TEMP"]
        .into_iter()
        .filter_map(std::env::var_os)
        .map(Into::into)
        .chain(std::iter::once("/tmp".into()));

    for dir in dirs {
        let dir: PathBuf = dir;
        if let Ok(socket) = connect_to_socket_in_dir(dir).await {
            return Ok(socket);
        }
    }

    Err(io::Error::new(
        io::ErrorKind::NotFound,
        "Unix socket not present",
    ))
}

async fn connect_to_socket_in_dir(directory: PathBuf) -> io::Result<UnixStream> {
    for i in 0..10 {
        let path_string = directory.join(Path::new(&("discord-ipc-".to_owned() + &i.to_string())));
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
