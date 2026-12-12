/* last_seen.rs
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

// Keeps only the most recent log entry per package, in order of appearance.
pub struct LastSeenEntry<'a> {
    pub package: &'a str,
    pub action: &'a str,
    pub line: &'a str,
}

#[derive(Default)]
pub struct LastSeenList<'a> {
    entries: Vec<LastSeenEntry<'a>>,
}

impl<'a> LastSeenList<'a> {
    pub fn record(&mut self, package: &'a str, action: &'a str, line: &'a str) {
        self.entries.retain(|entry| entry.package != package);
        self.entries.push(LastSeenEntry {
            package,
            action,
            line,
        });
    }

    pub fn entries(&self) -> &[LastSeenEntry<'a>] {
        &self.entries
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn newer_entry_replaces_older_one_for_same_package() {
        let mut list = LastSeenList::default();
        list.record("foo", "installed", "line 1");
        list.record("bar", "installed", "line 2");
        list.record("foo", "removed", "line 3");

        let lines: Vec<&str> = list.entries().iter().map(|entry| entry.line).collect();
        assert_eq!(lines, ["line 2", "line 3"]);
    }
}
