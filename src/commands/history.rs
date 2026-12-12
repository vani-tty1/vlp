/* history.rs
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

use crate::line_filters::{is_pacman_command, is_transaction_end, is_transaction_start};
use crate::patterns::patterns;
use crate::window::last_n;

struct HistoryEntry<'a> {
    package: &'a str,
    action: &'a str,
    detail: &'a str,
}

struct Transaction<'a> {
    timestamp: Option<&'a str>,
    command: Option<&'a str>,
    entries: Vec<HistoryEntry<'a>>,
}

/// Unlike the other modes, `limit` counts the most recent *transactions*,
/// not matching log lines.
pub fn show_history(log_lines: &[String], limit: i64, output: &mut impl Write) -> io::Result<()> {
    let transactions = collect_transactions(log_lines);

    for transaction in last_n(&transactions, limit) {
        if transaction.entries.is_empty() {
            continue;
        }
        print_transaction(transaction, output)?;
    }
    Ok(())
}

fn collect_transactions(log_lines: &[String]) -> Vec<Transaction<'_>> {
    let mut transactions: Vec<Transaction> = Vec::new();
    let mut pending_command: Option<&str> = None;
    let mut transaction_is_open = false;

    for line in log_lines.iter().map(String::as_str) {
        if is_pacman_command(line) {
            if let Some(command) = extract_command(line) {
                pending_command = Some(command);
            }
            continue;
        }

        if is_transaction_start(line) {
            transactions.push(Transaction {
                timestamp: extract_timestamp(line),
                command: pending_command.take(),
                entries: Vec::new(),
            });
            transaction_is_open = true;
            continue;
        }

        if is_transaction_end(line) {
            transaction_is_open = false;
            continue;
        }

        if !transaction_is_open {
            continue;
        }

        if let (Some(entry), Some(transaction)) = (extract_entry(line), transactions.last_mut()) {
            transaction.entries.push(entry);
        }
    }

    transactions
}

fn extract_command(line: &str) -> Option<&str> {
    let captures = patterns().any_command.captures(line)?;
    captures.name("command").map(|command| command.as_str())
}

fn extract_timestamp(line: &str) -> Option<&str> {
    let captures = patterns().transaction_start.captures(line)?;
    captures
        .name("timestamp")
        .map(|timestamp| timestamp.as_str())
}

fn extract_entry(line: &str) -> Option<HistoryEntry<'_>> {
    let captures = patterns().history_entry.captures(line)?;
    Some(HistoryEntry {
        package: captures.name("package")?.as_str(),
        action: captures.name("action")?.as_str(),
        detail: captures.name("detail").map_or("", |detail| detail.as_str()),
    })
}

fn print_transaction(transaction: &Transaction, output: &mut impl Write) -> io::Result<()> {
    write!(output, "{}", transaction.timestamp.unwrap_or("?"))?;
    if let Some(command) = transaction.command {
        write!(output, "  {command}")?;
    }
    writeln!(output)?;

    for entry in &transaction.entries {
        writeln!(
            output,
            "  {:<10} {:<30} {}",
            entry.action, entry.package, entry.detail
        )?;
    }
    writeln!(output)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lines(raw: &[&str]) -> Vec<String> {
        raw.iter().map(|line| line.to_string()).collect()
    }

    #[test]
    fn groups_entries_under_their_transaction_and_command() {
        let log = lines(&[
            "[2026-01-01T10:00:00+0000] [PACMAN] Running 'pacman -Syu'",
            "[2026-01-01T10:00:01+0000] [ALPM] transaction started",
            "[2026-01-01T10:00:02+0000] [ALPM] upgraded foo (1.0-1 -> 1.1-1)",
            "[2026-01-01T10:00:03+0000] [ALPM] transaction completed",
            "[2026-01-01T10:00:04+0000] [ALPM] installed outside-tx (1.0-1)",
        ]);

        let transactions = collect_transactions(&log);

        assert_eq!(transactions.len(), 1);
        assert_eq!(transactions[0].command, Some("pacman -Syu"));
        assert_eq!(transactions[0].timestamp, Some("2026-01-01T10:00:01+0000"));
        assert_eq!(transactions[0].entries.len(), 1);
        assert_eq!(transactions[0].entries[0].package, "foo");
        assert_eq!(transactions[0].entries[0].detail, "1.0-1 -> 1.1-1");
    }

    #[test]
    fn command_only_applies_to_the_next_transaction() {
        let log = lines(&[
            "[t1] [PACMAN] Running 'pacman -S foo'",
            "[t2] [ALPM] transaction started",
            "[t3] [ALPM] transaction completed",
            "[t4] [ALPM] transaction started",
        ]);

        let transactions = collect_transactions(&log);

        assert_eq!(transactions[0].command, Some("pacman -S foo"));
        assert_eq!(transactions[1].command, None);
    }
}
