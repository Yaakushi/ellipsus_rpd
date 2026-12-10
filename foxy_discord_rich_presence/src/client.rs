use bytes::Bytes;
use tokio::io;
use uuid::Uuid;

use crate::{
    framing::{self, Opcode},
    protocol, transport,
};

pub use protocol::ActivityObject;

struct Connection {
    stream: transport::Stream,
}

impl Connection {
    async fn open(app_id: &str) -> io::Result<(Self, protocol::ReadyPayload)> {
        let mut stream = transport::connect().await?;

        let handshake_payload = Bytes::from(serde_json::to_vec(&protocol::HandshakePayload::new(
            app_id,
        ))?);

        let handshake_frame = framing::Frame {
            opcode: framing::Opcode::Handshake,
            payload: handshake_payload,
        };

        framing::write_frame(&mut stream, &handshake_frame).await?;

        let response = framing::read_frame(&mut stream).await?;

        if response.opcode == Opcode::Close {
            let error_payload =
                serde_json::from_slice::<protocol::HandshakeErrorPayload>(&response.payload)?;

            let message = format!(
                "Handshake Error {}: {}",
                error_payload.code, error_payload.message
            );

            return Err(io::Error::other(message));
        }

        if response.opcode == Opcode::Frame {
            let ready_payload =
                serde_json::from_slice::<protocol::ReadyPayload>(&response.payload)?;

            if ready_payload.evt == "READY" {
                #[cfg(debug_assertions)]
                println!("{ready_payload:#?}");

                tracing::info!(
                    "Connected to Discord - User: {}",
                    ready_payload.data.user.username
                );

                return Ok((Self { stream }, ready_payload));
            }
        }

        Err(io::Error::new(
            io::ErrorKind::Unsupported,
            format!(
                "Received unexpected frame: opcode={:#?} payload={:#?}",
                response.opcode, response.payload
            ),
        ))
    }

    async fn send(&mut self, frame: framing::Frame) -> io::Result<framing::Frame> {
        framing::write_frame(&mut self.stream, &frame).await?;

        let response_frame = framing::read_frame(&mut self.stream).await?;

        Ok(framing::Frame {
            opcode: response_frame.opcode,
            payload: response_frame.payload,
        })
    }
}

pub struct Client {
    app_id: String,
    ipc_connection: Option<Connection>,
    last_rich_presence: Option<ActivityObject>,
}

impl Client {
    pub async fn new(app_id: String) -> io::Result<Self> {
        if app_id.bytes().any(|b| !b.is_ascii_digit())
            || !app_id.parse::<u64>().is_ok_and(|num_id| num_id != 0)
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "Invalid application ID",
            ));
        }

        Ok(Self {
            app_id,
            ipc_connection: None,
            last_rich_presence: None,
        })
    }

    const MAX_RETRY_ATTEMPTS: u8 = 3;

    pub async fn send_rich_presence_update(
        &mut self,
        data: Option<ActivityObject>,
    ) -> io::Result<bool> {
        fn handle_failure(client: &mut Client, attempts: &mut u8) {
            client.ipc_connection = None;
            *attempts += 1;
        }

        let mut attempts = 0u8;
        loop {
            if attempts > Self::MAX_RETRY_ATTEMPTS {
                break;
            }

            if self.ipc_connection.is_none() {
                let new_connection = Connection::open(&self.app_id).await;

                if let Ok(connection) = new_connection {
                    self.ipc_connection = Some(connection.0);
                    let ready_payload = connection.1;
                    self.last_rich_presence = None;

                    #[cfg(debug_assertions)]
                    println!(
                        "Connected: {} ({})",
                        ready_payload.data.user.username,
                        ready_payload
                            .data
                            .user
                            .global_name
                            .unwrap_or("<no global nickname>".into())
                    );
                }
            }

            if let Some(connection) = &mut self.ipc_connection {
                // TODO: empty packet queue >.<

                // Needs to update?
                if data != self.last_rich_presence {
                    let uuid = Uuid::new_v4().to_string();

                    let activity_payload = serde_json::to_vec(&protocol::SetActivityPayload {
                        cmd: "SET_ACTIVITY".to_owned(),
                        args: protocol::ActivityArgs {
                            pid: std::process::id(),
                            activity: data.clone(),
                        },
                        nonce: uuid,
                    });

                    if activity_payload.is_err() {
                        handle_failure(self, &mut attempts);
                        continue;
                    }

                    let activity_payload = Bytes::from(activity_payload.unwrap());

                    let frame = framing::Frame {
                        opcode: Opcode::Frame,
                        payload: activity_payload,
                    };

                    let send_response = connection.send(frame).await;

                    if let Ok(response) = send_response {
                        // TODO: Validate response.
                        #[cfg(debug_assertions)]
                        println!("Received response to SET_ACTIVITY: {response:#?}");
                        self.last_rich_presence = data;
                        return Ok(true);
                    } else if let Err(err) = send_response {
                        #[cfg(debug_assertions)]
                        eprintln!("Error while attempting to send/receive: {err:#?}")
                    }

                    handle_failure(self, &mut attempts);
                } else {
                    return Ok(false);
                }
            } else {
                handle_failure(self, &mut attempts);
            }
        }

        Err(io::Error::new(
            io::ErrorKind::NetworkUnreachable,
            format!(
                "Couldn't reach the IPC connection after {} retries.",
                Self::MAX_RETRY_ATTEMPTS
            ),
        ))
    }
}
