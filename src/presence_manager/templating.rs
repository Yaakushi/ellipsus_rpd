// Copyright (C) 2026 Khloe Camargo
// This program is free software: you can redistribute it and/or modify it under the terms of the GNU General Public License as published by the Free Software Foundation, either version 3 of the License, or (at your option) any later version.
//
// This program is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the GNU General Public License for more details.
//
// You should have received a copy of the GNU General Public License along with this program. If not, see <https://www.gnu.org/licenses/>.

pub fn render(template: &str, vars: &[(&str, impl AsRef<str>)]) -> String {
    let mut output = String::with_capacity(template.len());
    let mut rest = template;
    while let Some(start) = rest.find('{') {
        output.push_str(&rest[..start]);
        let after = &rest[start + 1..];
        if let Some(end) = after.find('}') {
            let key = &after[..end];
            if let Some((_, value)) = vars.iter().find(|(k, _)| *k == key) {
                output.push_str(value.as_ref());
            } else {
                output.push_str(&rest[start..start + end + 2]);
            }
            rest = &rest[start + end + 2..];
        } else {
            output.push_str(&rest[start..]);
            rest = "";
        }
    }

    output.push_str(rest);

    output
}

#[cfg(test)]
mod tests {
    use std::borrow::Cow;

    use super::*;
    use pretty_assertions::assert_eq;

    const TEST_CHAPTER: &str = "Test chapter";
    const TEST_FOLDER: &str = "Very foxy story";
    const TEST_WORD_COUNT: &str = "123,456";

    fn get_test_variables() -> Vec<(&'static str, Cow<'static, str>)> {
        vec![
            ("chapter", Cow::Borrowed(TEST_CHAPTER)),
            ("folder_name", Cow::Borrowed(TEST_FOLDER)),
            ("word_count", Cow::Owned(TEST_WORD_COUNT.into())),
        ]
    }

    mod replaced {
        use super::{assert_eq, *};

        #[test]
        fn single_placeholder_in_string() {
            let string = "{word_count} foxy words right now...";
            let expected_string = "123,456 foxy words right now...";

            assert_eq!(expected_string, render(string, &get_test_variables()));
        }

        #[test]
        fn multiple_placeholders_in_string() {
            let string = "Working on {folder_name} with {word_count} words already...";
            let expected_string = "Working on Very foxy story with 123,456 words already...";

            assert_eq!(expected_string, render(string, &get_test_variables()));
        }

        #[test]
        fn adjacent_placeholders() {
            let string = "{chapter}{word_count}";
            let expected_string = "Test chapter123,456";

            assert_eq!(expected_string, render(string, &get_test_variables()));
        }

        #[test]
        fn repeated_placeholders() {
            let string = "{word_count} / {word_count}";
            let expected_string = "123,456 / 123,456";

            assert_eq!(expected_string, render(string, &get_test_variables()));
        }
    }

    mod left_as_is {
        use super::{assert_eq, *};

        #[test]
        fn no_placeholders_in_template() {
            let string = "testing! very cool";

            assert_eq!(string, render(string, &get_test_variables()));
        }

        #[test]
        fn unknown_placeholder() {
            let string = "look at that {coolfox}, wowie!";

            assert_eq!(string, render(string, &get_test_variables()));
        }

        #[test]
        fn lone_closing_brace() {
            let string = "templating is cool...}";

            assert_eq!(string, render(string, &get_test_variables()));
        }

        #[test]
        fn empty_braces() {
            let string = "{}";

            assert_eq!(string, render(string, &get_test_variables()));
        }

        #[test]
        fn placeholder_enclosed_by_double_brackets() {
            let string = "{{word_count}}";

            assert_eq!(string, render(string, &get_test_variables()));
        }
    }

    mod edge_cases {
        use super::{assert_eq, *};

        #[test]
        fn empty_template() {
            assert_eq!("", render("", &get_test_variables()));
        }

        #[test]
        fn known_and_unknown_placeholders_mixed() {
            let string = "{fox} is working on {chapter} with {word_count}";
            let expected_string = "{fox} is working on Test chapter with 123,456";

            assert_eq!(expected_string, render(string, &get_test_variables()));
        }

        /// "{a {chapter}" is read as key "a {chapter", and since that's unknown,
        /// it's not replaced. It's possible to fix it, but I'm not sure it's worth
        /// the effort.
        #[test]
        fn valid_placeholder_after_stray_brace() {
            let string = "{a {chapter} is wolfy...";

            assert_eq!(string, render(string, &get_test_variables()));
        }

        #[test]
        fn unicode_text() {
            let string = "{word_count} 🦊 — {chapter}";
            let expected_string = "123,456 🦊 — Test chapter";

            assert_eq!(expected_string, render(string, &get_test_variables()));
        }

        /// A valid placeholder in a variable value shouldn't be replaced again.
        #[test]
        fn value_containing_placeholder() {
            let variables = vec![
                (
                    "chapter",
                    Cow::Borrowed("Like Two Sleepy Little Ants — {word_count}"),
                ),
                ("folder_name", Cow::Borrowed(TEST_FOLDER)),
                ("word_count", Cow::Owned(TEST_WORD_COUNT.into())),
            ];

            let string = "Foxy chapter: {chapter}";
            let expected_string = "Foxy chapter: Like Two Sleepy Little Ants — {word_count}";

            assert_eq!(expected_string, render(string, &variables));
        }

        // Placeholders are case-sensitive, and all of the valid ones are lower
        // case, so capitalizing should means this is an invalid key.
        #[test]
        fn capitalized_placeholder() {
            let string = "Fox {Chapter}";

            assert_eq!(string, render(string, &get_test_variables()));
        }

        #[test]
        fn valid_placeholder_and_unclosed_placeholder() {
            let string = "{word_count} words for {a fox!";
            let expected_string = "123,456 words for {a fox!";

            assert_eq!(expected_string, render(string, &get_test_variables()));
        }
    }
}
