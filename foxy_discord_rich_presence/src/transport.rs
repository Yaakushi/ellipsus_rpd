// Copyright (C) 2026 Khloe Camargo
// This program is free software: you can redistribute it and/or modify it under the terms of the GNU General Public License as published by the Free Software Foundation, either version 3 of the License, or (at your option) any later version.
//
// This program is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the GNU General Public License for more details.
//
// You should have received a copy of the GNU General Public License along with this program. If not, see <https://www.gnu.org/licenses/>.

use tokio::io::{AsyncRead, AsyncWrite, AsyncWriteExt, Result};

pub(crate) trait DiscordIpc {
    type DiscordIpcStream: AsyncWrite + AsyncRead + Unpin;

    async fn find_socket() -> Result<Self::DiscordIpcStream>;
}

#[cfg(unix)]
mod unix_transport;

#[cfg(windows)]
mod windows_transport;

use tokio::net::UnixStream;
#[cfg(unix)]
pub(crate) use unix_transport::UnixTransport as Transport;

#[cfg(windows)]
pub(crate) use windows_transport::WindowsTransport as Transport;
