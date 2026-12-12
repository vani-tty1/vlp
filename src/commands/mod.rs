/* mod.rs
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

mod history;
mod installed;
mod sync_commands;
mod upgraded;
mod warnings;

use std::io::{self, Write};

use crate::cli::Mode;

pub fn run(
    mode: Mode,
    log_lines: &[String],
    limit: i64,
    output: &mut impl Write,
) -> io::Result<()> {
    match mode {
        Mode::Installed => installed::show_installed(log_lines, limit, output),
        Mode::ShowCommands => sync_commands::show_sync_commands(log_lines, limit, output),
        Mode::Upgraded => upgraded::show_upgraded(log_lines, limit, output),
        Mode::ShowHistory => history::show_history(log_lines, limit, output),
        Mode::ShowWarnings => warnings::show_warnings(log_lines, limit, output),
    }
}
