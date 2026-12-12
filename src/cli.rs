/* cli.rs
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

pub const DEFAULT_LIMIT: i64 = 20;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Installed,
    ShowCommands,
    Upgraded,
    ShowHistory,
    ShowWarnings,
}

#[derive(Debug, PartialEq, Eq)]
pub enum CliAction {
    ShowHelp,
    ShowVersion,
    Run { mode: Mode, limit: i64 },
}

#[derive(Debug, PartialEq, Eq)]
pub struct UsageError;

/// `args` excludes the program name.
pub fn parse_args(args: &[String]) -> Result<CliAction, UsageError> {
    let first_arg = args.first().map(String::as_str);

    match first_arg {
        Some("--help" | "-h") => return Ok(CliAction::ShowHelp),
        Some("--version" | "-v") => return Ok(CliAction::ShowVersion),
        _ => {}
    }

    let mode = first_arg.and_then(parse_mode).ok_or(UsageError)?;
    let limit = match args.get(1) {
        Some(raw_limit) => raw_limit.parse::<i64>().map_err(|_| UsageError)?,
        None => DEFAULT_LIMIT,
    };

    Ok(CliAction::Run { mode, limit })
}

fn parse_mode(flag: &str) -> Option<Mode> {
    match flag {
        "--installed" | "-i" => Some(Mode::Installed),
        "--show-commands" | "-c" => Some(Mode::ShowCommands),
        "--upgraded" | "-u" => Some(Mode::Upgraded),
        "--show-hist" | "-s" => Some(Mode::ShowHistory),
        "--show-warnings" | "-w" => Some(Mode::ShowWarnings),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(args: &[&str]) -> Result<CliAction, UsageError> {
        let owned: Vec<String> = args.iter().map(|arg| arg.to_string()).collect();
        parse_args(&owned)
    }

    #[test]
    fn mode_flag_is_required() {
        assert_eq!(parse(&[]), Err(UsageError));
        assert_eq!(parse(&["20"]), Err(UsageError));
    }

    #[test]
    fn limit_defaults_when_omitted() {
        assert_eq!(
            parse(&["-i"]),
            Ok(CliAction::Run {
                mode: Mode::Installed,
                limit: DEFAULT_LIMIT
            })
        );
    }

    #[test]
    fn limit_must_be_a_number() {
        assert_eq!(parse(&["-u", "abc"]), Err(UsageError));
        assert_eq!(
            parse(&["--upgraded", "5"]),
            Ok(CliAction::Run {
                mode: Mode::Upgraded,
                limit: 5
            })
        );
    }

    #[test]
    fn help_and_version_only_count_as_first_argument() {
        assert_eq!(parse(&["-h"]), Ok(CliAction::ShowHelp));
        assert_eq!(parse(&["--version"]), Ok(CliAction::ShowVersion));
        assert_eq!(parse(&["-i", "--help"]), Err(UsageError));
    }
}
