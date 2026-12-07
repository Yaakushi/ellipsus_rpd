// Copyright (C) 2026 Khloe Camargo
// This program is free software: you can redistribute it and/or modify it under the terms of the GNU General Public License as published by the Free Software Foundation, either version 3 of the License, or (at your option) any later version.
//
// This program is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the GNU General Public License for more details.
//
// You should have received a copy of the GNU General Public License along with this program. If not, see <https://www.gnu.org/licenses/>.

use bytes::Bytes;
use tokio::io::{self, AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};

const MAXIMUM_PAYLOAD_SIZE: usize = 1024 * 1024;

#[derive(Debug)]
pub(crate) struct Frame {
    pub opcode: Opcode,
    pub payload: Bytes,
}

const HANDSHAKE_OPCODE: u32 = 0;
const FRAME_OPCODE: u32 = 1;
const CLOSE_OPCODE: u32 = 2;
const PING_OPCODE: u32 = 3;
const PONG_OPCODE: u32 = 4;

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Opcode {
    Handshake = HANDSHAKE_OPCODE,
    Frame = FRAME_OPCODE,
    Close = CLOSE_OPCODE,
    Ping = PING_OPCODE,
    Pong = PONG_OPCODE,
}

impl TryFrom<u32> for Opcode {
    type Error = io::Error;

    fn try_from(value: u32) -> Result<Self, Self::Error> {
        match value {
            HANDSHAKE_OPCODE => Ok(Self::Handshake),
            FRAME_OPCODE => Ok(Self::Frame),
            CLOSE_OPCODE => Ok(Self::Close),
            PING_OPCODE => Ok(Self::Ping),
            PONG_OPCODE => Ok(Self::Pong),
            _ => Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("Attempted to convert invalid opcode ({value})"),
            )),
        }
    }
}

pub(crate) async fn read_frame(stream: &mut (impl AsyncRead + Unpin)) -> io::Result<Frame> {
    let opcode = stream.read_u32_le().await?;
    let payload_len = stream.read_u32_le().await?;

    let buffer_len = usize::try_from(payload_len).map_err(io::Error::other)?;

    if buffer_len > MAXIMUM_PAYLOAD_SIZE {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("Discord IPC payload length is too big ({buffer_len} bytes)"),
        ));
    }

    let mut payload = vec![0u8; buffer_len];

    stream.read_exact(&mut payload).await?;

    Ok(Frame {
        opcode: Opcode::try_from(opcode)?,
        payload: Bytes::from(payload),
    })
}

pub(crate) async fn write_frame(
    stream: &mut (impl AsyncWrite + Unpin),
    frame: &Frame,
) -> io::Result<()> {
    let payload_len = u32::try_from(frame.payload.len()).map_err(io::Error::other)?;

    stream
        .write_all(&(frame.opcode as u32).to_le_bytes())
        .await?;
    stream.write_all(&payload_len.to_le_bytes()).await?;
    stream.write_all(&frame.payload).await?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn empty_frame_round_trip() {
        let (mut writer, mut reader) = tokio::io::duplex(1024);

        write_frame(
            &mut writer,
            &Frame {
                opcode: Opcode::Handshake,
                payload: Bytes::new(),
            },
        )
        .await
        .expect("couldn't write frame");

        let recvd_frame = read_frame(&mut reader)
            .await
            .expect("failed to receive frame");

        assert_eq!(
            recvd_frame.opcode,
            Opcode::Handshake,
            "received opcode doesn't match"
        );

        assert!(
            recvd_frame.payload.is_empty(),
            "received payload wasn't empty"
        );
    }

    #[tokio::test]
    async fn regular_frame_round_trip() {
        let (mut writer, mut reader) = tokio::io::duplex(1024);

        let payload = Bytes::from_static(b"very foxy");

        write_frame(
            &mut writer,
            &Frame {
                opcode: Opcode::Frame,
                payload: payload.clone(),
            },
        )
        .await
        .expect("couldn't write frame");

        let recvd_frame = read_frame(&mut reader)
            .await
            .expect("failed to receive frame");

        assert_eq!(
            recvd_frame.opcode,
            Opcode::Frame,
            "incorrect opcode received back"
        );

        assert_eq!(
            recvd_frame.payload, payload,
            "incorrect payload received back",
        );
    }

    #[tokio::test]
    async fn recv_oversized_frame_errors() {
        let (mut writer, mut reader) = tokio::io::duplex(8);
        let payload_len =
            u32::try_from(MAXIMUM_PAYLOAD_SIZE + 1).expect("couldn't generate payload size");

        writer.write_u32_le(0).await.expect("couldn't write opcode");

        writer
            .write_u32_le(payload_len)
            .await
            .expect("couldn't write payload length");

        drop(writer);

        let read_res = read_frame(&mut reader).await;

        let read_error = read_res.expect_err("read_frame didn't error");

        assert_eq!(
            read_error.kind(),
            io::ErrorKind::InvalidData,
            "wrong error type received",
        );
    }

    #[tokio::test]
    async fn insufficient_payload_read_errors() {
        let (mut writer, mut reader) = tokio::io::duplex(128);

        writer.write_u32_le(0).await.expect("couldn't write opcode");
        writer
            .write_u32_le(64)
            .await
            .expect("couldn't write payload length");
        writer
            .write_all(&[0u8; 32])
            .await
            .expect("couldn't write partial payload");

        drop(writer);

        let read_err = read_frame(&mut reader)
            .await
            .expect_err("read_frame didn't error");

        assert_eq!(
            read_err.kind(),
            io::ErrorKind::UnexpectedEof,
            "wrong error type returned"
        );
    }

    #[tokio::test]
    async fn truncated_header_read_errors() {
        let (mut writer, mut reader) = tokio::io::duplex(128);

        writer.write_u32_le(0).await.expect("couldn't write opcode");
        writer
            .write_u16_le(64)
            .await
            .expect("couldn't write partial payload length");

        drop(writer);

        let read_err = read_frame(&mut reader)
            .await
            .expect_err("read_frame didn't error");

        assert_eq!(
            read_err.kind(),
            io::ErrorKind::UnexpectedEof,
            "wrong error type returned"
        );
    }

    #[tokio::test]
    async fn empty_stream_read_errors() {
        // Immediately closes reader.
        let (_, mut reader) = tokio::io::duplex(128);

        let read_err = read_frame(&mut reader)
            .await
            .expect_err("read_frame didn't error");

        assert_eq!(
            read_err.kind(),
            io::ErrorKind::UnexpectedEof,
            "wrong error type returned"
        );
    }

    #[tokio::test]
    async fn unknown_opcode_read_errors() {
        let (mut writer, mut reader) = tokio::io::duplex(8);

        writer
            .write_u32_le(67)
            .await
            .expect("couldn't write opcode");

        writer
            .write_u32_le(0)
            .await
            .expect("couldn't write payload length");

        let read_res = read_frame(&mut reader)
            .await
            .expect_err("read_frame didn't error");

        assert_eq!(
            read_res.kind(),
            io::ErrorKind::InvalidData,
            "wrong error type returned"
        );
    }
}
