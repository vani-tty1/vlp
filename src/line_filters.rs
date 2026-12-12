/* line_filters.rs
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

// Cheap substring checks used to discard most log lines before running regexes.

pub fn matching_lines<'a>(lines: &'a [String], predicate: fn(&str) -> bool) -> Vec<&'a str> {
    lines
        .iter()
        .map(String::as_str)
        .filter(|line| predicate(line))
        .collect()
}

pub fn is_install_or_remove(line: &str) -> bool {
    line.contains("] installed") || line.contains("] removed")
}

pub fn is_upgrade(line: &str) -> bool {
    line.contains("] upgraded")
}

pub fn is_pacman_command(line: &str) -> bool {
    line.contains("[PACMAN] Running 'pacman")
}

pub fn is_warning(line: &str) -> bool {
    line.contains("] warning:")
}

pub fn is_transaction_start(line: &str) -> bool {
    line.contains("[ALPM] transaction started")
}

pub fn is_transaction_end(line: &str) -> bool {
    line.contains("[ALPM] transaction completed")
}
