// Copyright (C) 2026 Khloe Camargo
// This program is free software: you can redistribute it and/or modify it under the terms of the GNU General Public License as published by the Free Software Foundation, either version 3 of the License, or (at your option) any later version.
//
// This program is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the GNU General Public License for more details.
//
// You should have received a copy of the GNU General Public License along with this program. If not, see <https://www.gnu.org/licenses/>.

mod templating;

use std::{borrow::Cow, time::Duration};

use tokio::{
    sync::{mpsc::Sender, oneshot},
    time::interval,
};

use crate::{
    config,
    state_manager::{self, EllipsusTab},
    web_server,
};

pub struct PresenceManager {
    staterequest_transmitter: Sender<state_manager::StateRequest>,
    discord_config: config::DiscordConfig,
    rich_presence_config: config::RichPresenceConfig,
}

impl PresenceManager {
    pub fn new(
        discord_config: config::DiscordConfig,
        rich_presence_config: config::RichPresenceConfig,
        staterequest_transmitter: Sender<state_manager::StateRequest>,
    ) -> Self {
        Self {
            staterequest_transmitter,
            discord_config,
            rich_presence_config,
        }
    }

    fn get_word_count_string(word_count: Option<u32>) -> String {
        if let Some(mut word_count) = word_count {
            let mut number_string = word_count.to_string();
            let mut pointer = number_string.len();

            while number_string[0..pointer].len() > 3 {
                pointer -= 3;
                number_string.insert(pointer, ',');
            }

            number_string
            //let mut formatted_word_count = if word_count > 999 {
            //    format!("{:03}", (word_count % 1000))
            //} else {
            //    format!("{}", (word_count % 1000))
            //};
            //word_count /= 1000;

            //while word_count > 0 {
            //    if word_count > 999 {
            //        formatted_word_count =
            //            format!("{:03},{}", word_count % 1000, formatted_word_count);
            //    } else {
            //        formatted_word_count =
            //            format!("{},{}", word_count % 1000, formatted_word_count);
            //    }
            //    word_count /= 1000;
            //}
            //formatted_word_count.to_string()
        } else {
            // TODO: Make this customizable.
            "".to_owned()
        }
    }

    fn generate_templating_variables<'a>(
        tab: &'a EllipsusTab,
        chapter_error_string: &'a str,
        folder_error_string: &'a str,
    ) -> Vec<(&'static str, Cow<'a, str>)> {
        let EllipsusTab {
            heartbeat,
            // I can't see why an user would need a timestamp from a monotonic clock
            last_updated_at: _,
            created_at: _,
        } = tab;

        let web_server::Heartbeat {
            // Our internal UUIDv4 for a tab. Useless for an user...
            tab_id: _,
            // Ellipsus's document_id. Probably not very smart to expose to the public :)
            document_id: _,
            chapter,
            folder_name,
            word_count,
            // Can't see how this would be useful either, to be honest.
            last_focused: _,
        } = heartbeat;

        let templating_variables: Vec<(&str, Cow<'_, str>)> = vec![
            (
                "chapter",
                chapter.as_deref().unwrap_or(chapter_error_string).into(),
            ),
            (
                "folder_name",
                folder_name.as_deref().unwrap_or(folder_error_string).into(),
            ),
            (
                "word_count",
                Self::get_word_count_string(*word_count).into(),
            ),
        ];

        templating_variables
    }

    pub async fn run(self) {
        let mut update_discord_timer = interval(Duration::from_secs(15));

        let app_id = self.discord_config.application_id.unwrap().to_string();

        let mut client = foxy_discord_rich_presence::client::Client::new(app_id)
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
                let variables = Self::generate_templating_variables(
                    &tab,
                    &self.rich_presence_config.missing_chapter_string,
                    &self.rich_presence_config.missing_folder_string,
                );

                let payload = Some(
                    foxy_discord_rich_presence::client::ActivityObject::new()
                        .with_name(templating::render(
                            &self.rich_presence_config.app_name,
                            &variables,
                        ))
                        .with_details(
                            Some(templating::render(
                                &self.rich_presence_config.details_string,
                                &variables,
                            )),
                            None,
                        )
                        .with_state(
                            Some(templating::render(
                                &self.rich_presence_config.state_string,
                                &variables,
                            )),
                            None,
                        )
                        .with_timestamps(tab.created_at, None),
                );

                if let Err(err) = client.send_rich_presence_update(payload).await {
                    eprintln!("couldn't set activity: {err:#?}");
                }
            } else if let Err(err) = client.send_rich_presence_update(None).await {
                eprintln!("couldn't set activity: {err:#?}");
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    mod word_count {
        use super::{assert_eq, *};

        const WORD_COUNT_FN: fn(Option<u32>) -> String = PresenceManager::get_word_count_string;
        fn fmt(n: u32) -> String {
            PresenceManager::get_word_count_string(Some(n))
        }

        #[test]
        fn none_is_empty_string() {
            assert_eq!("", WORD_COUNT_FN(None));
        }

        #[test]
        fn zero() {
            assert_eq!("0", fmt(0));
        }

        #[test]
        fn six_seven_has_no_extra_padding() {
            assert_eq!("67", fmt(67));
        }

        #[test]
        fn below_one_thousand_has_no_separator() {
            assert_eq!("999", fmt(999));
        }

        #[test]
        fn one_thousand_gets_a_separator() {
            assert_eq!("1,000", fmt(1_000));
        }

        #[test]
        fn a_thousand_and_five_keeps_zero_padding() {
            assert_eq!("1,005", fmt(1_005));
        }

        #[test]
        fn a_thousand_and_fifty_keeps_zero_padding() {
            assert_eq!("1,050", fmt(1_050));
        }

        #[test]
        fn five_digit_numbers_get_no_zero_padding() {
            assert_eq!("12,345", fmt(12_345));
        }

        #[test]
        fn largest_value_with_one_separator() {
            assert_eq!("999,999", fmt(999_999));
        }

        #[test]
        fn one_million_gets_two_separators() {
            assert_eq!("1,000,000", fmt(1_000_000));
        }

        #[test]
        fn one_million_and_onegets_two_separators_and_correct_zero_padding() {
            assert_eq!("1,000,001", fmt(1_000_001));
        }

        #[test]
        fn u32_max_has_three_separators() {
            assert_eq!("4,294,967,295", fmt(u32::MAX));
        }
    }
}
