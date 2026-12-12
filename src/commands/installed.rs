/* installed.rs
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

use std::io::{self, Write};

use crate::last_seen::LastSeenList;
use crate::line_filters::{is_install_or_remove, matching_lines};
use crate::patterns::patterns;
use crate::window::last_n;

// Packages whose most recent action in the window was "installed",
// i.e. currently installed according to the log.
pub fn show_installed(log_lines: &[String], limit: i64, output: &mut impl Write) -> io::Result<()> {
    let candidate_lines = matching_lines(log_lines, is_install_or_remove);
    let recent_lines = last_n(&candidate_lines, limit);

    let mut last_seen = LastSeenList::default();
    for &line in recent_lines {
        if let Some(captures) = patterns().install_or_remove.captures(line) {
            last_seen.record(
                captures.name("package").map_or("", |m| m.as_str()),
                captures.name("action").map_or("", |m| m.as_str()),
                line,
            );
        }
    }

    for entry in last_seen.entries() {
        if entry.action == "installed" {
            writeln!(output, "{}", entry.line)?;
        }
    }
    Ok(())
}
