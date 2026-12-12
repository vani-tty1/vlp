/* sync_commands.rs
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

use crate::line_filters::{is_pacman_command, matching_lines};
use crate::patterns::patterns;
use crate::window::last_n;

pub fn show_sync_commands(
    log_lines: &[String],
    limit: i64,
    output: &mut impl Write,
) -> io::Result<()> {
    let command_lines = matching_lines(log_lines, is_pacman_command);

    for &line in last_n(&command_lines, limit) {
        let command = patterns()
            .any_command
            .captures(line)
            .and_then(|captures| captures.name("command"))
            .map_or(line, |command| command.as_str());
        writeln!(output, "{command}")?;
    }
    Ok(())
}
