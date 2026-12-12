/* main.rs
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

mod cli;
mod commands;
mod last_seen;
mod line_filters;
mod log_source;
mod messages;
mod patterns;
mod window;

use std::env;
use std::io::{self, BufWriter, ErrorKind, Write};
use std::process::ExitCode;

use cli::CliAction;

fn main() -> ExitCode {
    let args: Vec<String> = env::args_os()
        .skip(1)
        .map(|arg| arg.to_string_lossy().into_owned())
        .collect();

    match cli::parse_args(&args) {
        Ok(CliAction::ShowHelp) => {
            messages::print_help();
            ExitCode::SUCCESS
        }
        Ok(CliAction::ShowVersion) => {
            messages::print_version();
            ExitCode::SUCCESS
        }
        Ok(CliAction::Run { mode, limit }) => run_mode(mode, limit),
        Err(_) => {
            messages::print_usage_error();
            ExitCode::FAILURE
        }
    }
}

fn run_mode(mode: cli::Mode, limit: i64) -> ExitCode {
    let log_lines = log_source::read_all_log_lines();

    let stdout = io::stdout();
    let mut output = BufWriter::new(stdout.lock());

    let result = commands::run(mode, &log_lines, limit, &mut output).and_then(|()| output.flush());

    match result {
        Ok(()) => ExitCode::SUCCESS,
        // Happens when piping into `head` and friends; not worth an error message.
        Err(error) if error.kind() == ErrorKind::BrokenPipe => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{}: {error}", messages::PROGRAM_NAME);
            ExitCode::FAILURE
        }
    }
}
