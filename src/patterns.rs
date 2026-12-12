/* pattern.rs
 *
 * Copyright 2026 Giovanni
 *
 * This program is free software: you can redistribute it and/or modify
 * it under the terms of the GNU General Public License as published by
 * the Free Software Foundation, either version 3 of the License, or
 * (at your option) any later version.
 *
 * This program is distributed in the hope that it will be useful,
 * but WITHOUT ANY WARRANTY; without even the implied warranty of
 * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
 * GNU General Public License for more details.
 *
 * You should have received a copy of the GNU General Public License
 * along with this program.  If not, see <https://www.gnu.org/licenses/>.
 *
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

use std::sync::OnceLock;

use regex::Regex;

// Every pacman.log line starts with one or more "[...]" tags.
const LOG_TAGS: &str = r"(?:\[[^\]]*\][ \t]*)+";

pub struct Patterns {
    // "installed" or "removed" lines; captures `action` and `package`.
    pub install_or_remove: Regex,
    // "upgraded" lines; captures `package`.
    pub upgrade: Regex,
    // Any "Running 'pacman ...'" line; captures `command`.
    pub any_command: Regex,
    // "[ALPM] transaction started" line; captures `timestamp`.
    pub transaction_start: Regex,
    // Package action with version detail; captures `action`, `package`, `detail`.
    pub history_entry: Regex,
}

pub fn patterns() -> &'static Patterns {
    static PATTERNS: OnceLock<Patterns> = OnceLock::new();
    PATTERNS.get_or_init(Patterns::compile)
}

impl Patterns {
    fn compile() -> Self {
        Self {
            install_or_remove: compile(&format!(
                r"^{LOG_TAGS}(?P<action>installed|removed) (?P<package>[^ ]+) .*$"
            )),
            upgrade: compile(&format!(
                r"^{LOG_TAGS}upgraded (?P<package>[^ ]+) \([^)]+\).*$"
            )),
            any_command: compile(&format!(r"{LOG_TAGS}Running '(?P<command>pacman[^']*)'")),
            transaction_start: compile(
                r"^\[(?P<timestamp>[^\]]*)\][ \t]*\[ALPM\] transaction started",
            ),
            history_entry: compile(&format!(
                r"^{LOG_TAGS}(?P<action>installed|removed|upgraded|downgraded|reinstalled) (?P<package>[^ ]+) \((?P<detail>[^)]*)\).*$"
            )),
        }
    }
}

fn compile(pattern: &str) -> Regex {
    Regex::new(pattern).unwrap_or_else(|error| panic!("invalid built-in regex: {error}"))
}
