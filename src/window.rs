/* window.rs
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

// Last `limit` items; a non-positive or oversized limit means "all of them".
pub fn last_n<T>(items: &[T], limit: i64) -> &[T] {
    match usize::try_from(limit) {
        Ok(count) if count > 0 && count < items.len() => &items[items.len() - count..],
        _ => items,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn returns_trailing_items() {
        assert_eq!(last_n(&[1, 2, 3, 4], 2), [3, 4]);
    }

    #[test]
    fn non_positive_or_oversized_limit_returns_everything() {
        assert_eq!(last_n(&[1, 2, 3], 0), [1, 2, 3]);
        assert_eq!(last_n(&[1, 2, 3], -5), [1, 2, 3]);
        assert_eq!(last_n(&[1, 2, 3], 10), [1, 2, 3]);
    }
}
