// Copyright (C) 2026 Khloe Camargo
// This program is free software: you can redistribute it and/or modify it under the terms of the GNU General Public License as published by the Free Software Foundation, either version 3 of the License, or (at your option) any later version.
//
// This program is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the GNU General Public License for more details.
//
// You should have received a copy of the GNU General Public License along with this program. If not, see <https://www.gnu.org/licenses/>.

use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize)]
pub(crate) struct HandshakePayload {
    v: u32,
    client_id: String,
}

impl HandshakePayload {
    pub(crate) fn new(client_id: impl Into<String>) -> Self {
        Self {
            v: 1,
            client_id: client_id.into(),
        }
    }
}

#[derive(Debug, Deserialize)]
pub(crate) struct UserObject {
    id: String,
    pub(crate) username: String,
    discriminator: String,
    pub(crate) global_name: Option<String>,
    avatar: Option<String>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct ConfigObject {
    cdn_host: String,
    api_endpoint: String,
    environment: String,
}

#[derive(Debug, Deserialize)]
pub(crate) struct ReadyDataObject {
    v: u32,
    config: ConfigObject,
    pub(crate) user: UserObject,
}

#[derive(Debug, Deserialize)]
pub(crate) struct ReadyPayload {
    cmd: String,
    pub(crate) data: ReadyDataObject,
    pub(crate) evt: String,
}

#[derive(Debug, Deserialize)]
pub(crate) struct ErrorDataObject {
    pub(crate) code: u32,
    pub(crate) message: String,
}

/// Handshake errors only have a bare [ErrorDataObject] without all the other fields.
pub(crate) type HandshakeErrorPayload = ErrorDataObject;

#[derive(Debug, Deserialize)]
pub(crate) struct ErrorPayload {
    cmd: String,
    data: ErrorDataObject,
    evt: String,
    nonce: Option<String>,
}

const PLAYING_VALUE: u8 = 0;
const LISTENING_VALUE: u8 = 2;
const WATCHING_VALUE: u8 = 3;
const COMPETING_VALUE: u8 = 5;

#[repr(u8)]
#[derive(Debug, Clone, Copy, Serialize, Default, PartialEq)]
#[serde(into = "u8")]
pub enum ActivityType {
    #[default]
    Playing = PLAYING_VALUE,
    Listening = LISTENING_VALUE,
    Watching = WATCHING_VALUE,
    Competing = COMPETING_VALUE,
}

impl From<ActivityType> for u8 {
    fn from(value: ActivityType) -> Self {
        value as u8
    }
}

#[derive(Debug, Serialize, Clone, PartialEq)]
pub struct TimestampsObject {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end: Option<u64>,
}

#[derive(Debug, Serialize, PartialEq, Clone)]
pub(crate) struct PartyObject {
    id: String,
    size: [u32; 2],
}

#[derive(Debug, Serialize, PartialEq, Clone)]
pub(crate) struct ActivityAssetsObject {
    #[serde(skip_serializing_if = "Option::is_none")]
    large_image: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    large_text: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    large_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    small_image: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    small_text: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    small_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    invite_cover_image: Option<String>,
}

#[derive(Debug, Serialize, PartialEq, Clone)]
pub(crate) struct ActivitySecretsObject {
    #[serde(skip_serializing_if = "Option::is_none")]
    join: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    spectate: Option<String>,
    #[serde(rename = "match")]
    #[serde(skip_serializing_if = "Option::is_none")]
    match_secret: Option<String>,
}

#[derive(Debug, Serialize, PartialEq, Clone)]
pub(crate) struct ActivityButtonObject {
    label: String,
    url: String,
}

#[derive(Debug, Serialize, Default, PartialEq, Clone)]
pub struct ActivityObject {
    name: String,
    #[serde(rename = "type")]
    activity_type: ActivityType,
    #[serde(skip_serializing_if = "Option::is_none")]
    url: Option<String>,
    created_at: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    timestamps: Option<TimestampsObject>,
    #[serde(skip_serializing_if = "Option::is_none")]
    application_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    status_display_type: Option<u8>, // TODO: Make enum, like [ActivityType].
    #[serde(skip_serializing_if = "Option::is_none")]
    details: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    details_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    state: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    state_url: Option<String>,
    // Emoji field ignored since SET_ACTIVITY can't use it...
    #[serde(skip_serializing_if = "Option::is_none")]
    party: Option<PartyObject>,
    #[serde(skip_serializing_if = "Option::is_none")]
    assets: Option<ActivityAssetsObject>,
    #[serde(skip_serializing_if = "Option::is_none")]
    secrets: Option<ActivitySecretsObject>,
    #[serde(skip_serializing_if = "Option::is_none")]
    instance: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    flags: Option<u32>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    buttons: Vec<ActivityButtonObject>,
}

impl ActivityObject {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_name(mut self, name: String) -> Self {
        self.name = name;
        self
    }

    pub fn with_activity_type(mut self, activity_type: ActivityType) -> Self {
        self.activity_type = activity_type;
        self
    }

    pub fn with_url(mut self, url: Option<String>) -> Self {
        self.url = url;
        self
    }

    pub fn with_timestamps(mut self, start: Option<u64>, end: Option<u64>) -> Self {
        self.timestamps = if start.is_none() && end.is_none() {
            None
        } else {
            Some(TimestampsObject { start, end })
        };
        self
    }

    pub fn with_details(mut self, details: Option<String>, details_url: Option<String>) -> Self {
        self.details = details;
        self.details_url = details_url;
        self
    }

    pub fn with_state(mut self, state: Option<String>, state_url: Option<String>) -> Self {
        self.state = state;
        self.state_url = state_url;
        self
    }
}

#[derive(Debug, Serialize)]
pub(crate) struct ActivityArgs {
    pub(crate) pid: u32,
    pub(crate) activity: Option<ActivityObject>,
}

#[derive(Debug, Serialize)]
pub(crate) struct SetActivityPayload {
    pub(crate) cmd: String,
    pub(crate) args: ActivityArgs,
    pub(crate) nonce: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn activity_type_serializes_as_number() {
        for (activity_type, expected_value) in [
            (ActivityType::Playing, 0),
            (ActivityType::Listening, 2),
            (ActivityType::Watching, 3),
            (ActivityType::Competing, 5),
        ] {
            assert_eq!(
                serde_json::to_value(activity_type).unwrap_or_else(|err| {
                    panic!("Failed to serialize {activity_type:?}: {err:?}");
                }),
                expected_value,
                "{activity_type:?} serialized wrong"
            );
        }
    }
}
