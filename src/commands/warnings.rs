/* warnings.rs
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

use std::fs;
use std::io::{self, Write};
use std::os::unix::fs::PermissionsExt;
use std::os::unix::process::ExitStatusExt;
use std::process::Command;

use crate::line_filters::{is_warning, matching_lines};
use crate::messages::PROGRAM_NAME;
use crate::window::last_n;

const PACDIFF_LOCATIONS: [&str; 2] = ["/usr/bin/pacdiff", "/usr/local/bin/pacdiff"];

pub fn show_warnings(log_lines: &[String], limit: i64, output: &mut impl Write) -> io::Result<()> {
    let warning_lines = matching_lines(log_lines, is_warning);
    let recent_warnings = last_n(&warning_lines, limit);

    if recent_warnings.is_empty() {
        return writeln!(output, "No warnings found in the log.");
    }

    for warning in recent_warnings {
        writeln!(output, "{warning}")?;
    }
    output.flush()?;

    run_pacdiff(output)
}

// Warnings are almost always about .pacnew/.pacsave files; pacdiff lets the
// user merge or discard them, after which the warnings stop appearing.
fn run_pacdiff(output: &mut impl Write) -> io::Result<()> {
    if !pacdiff_is_installed() {
        eprintln!(
            "{PROGRAM_NAME}: pacdiff not found, install pacman-contrib to resolve these warnings"
        );
        return Ok(());
    }

    write!(
        output,
        "\nRunning pacdiff to resolve outstanding .pacnew/.pacsave files...\n\n"
    )?;
    output.flush()?;

    match Command::new("pacdiff").status() {
        Err(_) => eprintln!("{PROGRAM_NAME}: failed to run pacdiff"),
        Ok(status) => match (status.code(), status.signal()) {
            (Some(0), _) => {}
            (Some(code), _) => eprintln!("{PROGRAM_NAME}: pacdiff exited with status {code}"),
            (None, Some(signal)) => {
                eprintln!("{PROGRAM_NAME}: pacdiff was killed by signal {signal}")
            }
            (None, None) => {}
        },
    }
    Ok(())
}

fn pacdiff_is_installed() -> bool {
    PACDIFF_LOCATIONS
        .iter()
        .any(|location| is_executable_file(location))
}

fn is_executable_file(path: &str) -> bool {
    fs::metadata(path)
        .map(|metadata| metadata.is_file() && metadata.permissions().mode() & 0o111 != 0)
        .unwrap_or(false)
}
