/* log_source.rs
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

use std::fs::File;
use std::io::{BufRead, BufReader, Read};
use std::path::Path;

use flate2::read::MultiGzDecoder;

const LOG_PATH: &str = "/var/log/pacman.log";
const LOG_PATH_ROTATED: &str = "/var/log/pacman.log.1";
const LOG_PATH_ROTATED_GZ: &str = "/var/log/pacman.log.1.gz";

// Rotated log first (plain preferred over gzip), then the current log,
// so lines are in chronological order. Missing files are skipped.
pub fn read_all_log_lines() -> Vec<String> {
    let mut lines = Vec::new();

    if Path::new(LOG_PATH_ROTATED).exists() {
        append_lines_from_plain_file(LOG_PATH_ROTATED, &mut lines);
    } else if Path::new(LOG_PATH_ROTATED_GZ).exists() {
        append_lines_from_gzip_file(LOG_PATH_ROTATED_GZ, &mut lines);
    }

    if Path::new(LOG_PATH).exists() {
        append_lines_from_plain_file(LOG_PATH, &mut lines);
    }

    lines
}

fn append_lines_from_plain_file(path: &str, lines: &mut Vec<String>) {
    if let Ok(file) = File::open(path) {
        append_lines_from_reader(file, lines);
    }
}

fn append_lines_from_gzip_file(path: &str, lines: &mut Vec<String>) {
    if let Ok(file) = File::open(path) {
        append_lines_from_reader(MultiGzDecoder::new(file), lines);
    }
}

// Reads raw bytes so a stray non-UTF-8 byte in the log can't abort reading.
fn append_lines_from_reader(reader: impl Read, lines: &mut Vec<String>) {
    let mut reader = BufReader::new(reader);
    let mut raw_line = Vec::new();

    loop {
        raw_line.clear();
        match reader.read_until(b'\n', &mut raw_line) {
            Ok(0) | Err(_) => break,
            Ok(_) => {
                let line = String::from_utf8_lossy(&raw_line);
                lines.push(line.trim_end_matches(['\r', '\n']).to_owned());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use flate2::write::GzEncoder;
    use flate2::Compression;
    use std::io::Write;

    #[test]
    fn strips_line_endings_and_keeps_unterminated_last_line() {
        let mut lines = Vec::new();
        append_lines_from_reader(&b"first\r\nsecond\nthird"[..], &mut lines);
        assert_eq!(lines, ["first", "second", "third"]);
    }

    #[test]
    fn tolerates_invalid_utf8() {
        let mut lines = Vec::new();
        append_lines_from_reader(&b"bad \xff byte\n"[..], &mut lines);
        assert_eq!(lines.len(), 1);
    }

    #[test]
    fn reads_gzip_content() {
        let mut encoder = GzEncoder::new(Vec::new(), Compression::default());
        encoder.write_all(b"one\ntwo\n").unwrap();
        let compressed = encoder.finish().unwrap();

        let mut lines = Vec::new();
        append_lines_from_reader(MultiGzDecoder::new(&compressed[..]), &mut lines);
        assert_eq!(lines, ["one", "two"]);
    }
}
