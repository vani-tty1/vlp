/* messages.rs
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

use crate::cli::DEFAULT_LIMIT;

pub const PROGRAM_NAME: &str = env!("CARGO_PKG_NAME");
const PROGRAM_VERSION: &str = env!("CARGO_PKG_VERSION");

pub fn print_version() {
    println!("{PROGRAM_NAME} {PROGRAM_VERSION}\n");
    println!("Copyright (C) 2026 Giovanni.");
    println!("License GPLv3+: GNU GPL version 3 or later <https://gnu.org/licenses/gpl.html>");
    println!("This is free software; see the source for copying conditions.  There is NO");
    println!("warranty; not even for MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.\n");
    println!("Written by Giovanni.");
}

pub fn print_usage_error() {
    eprintln!(
        "Usage: {PROGRAM_NAME} {{-i|--installed | -c|--show-commands | -u|--upgraded | -s|--show-hist | -w|--show-warnings}} [n]"
    );
    eprintln!("Try '{PROGRAM_NAME} --help' for more information.");
}

pub fn print_help() {
    println!("Show recently installed packages, sync commands, upgrades,");
    println!("transaction history, or warnings from pacman.log. One mode flag is required.\n");
    println!("Usage: {PROGRAM_NAME} {{-i|-c|-u|-s|-w}} [n]\n");
    println!("   n                        for -i/-c/-u/-w: number of matching log lines to consider (default: {DEFAULT_LIMIT})");
    println!("                            for -s: number of most recent transactions to show (default: {DEFAULT_LIMIT})");
    println!("  -i, --installed           show packages recently installed according to the log");
    println!("  -c, --show-commands       show the last n user-initiated pacman commands");
    println!("  -u, --upgraded            show the last n package upgrades");
    println!(
        "  -s, --show-hist           show the last n transactions, packages grouped by transaction"
    );
    println!("  -w, --show-warnings       show the last n [ALPM] warnings (e.g. .pacnew/.pacsave files),");
    println!("                            then automatically run pacdiff to resolve them");
    println!("  -h, --help                display this help and exit");
    println!("  -v, --version             output version information and exit");
}

