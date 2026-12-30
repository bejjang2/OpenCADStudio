//! Text cells of a CSV table that is opened and saved again in a spreadsheet.
//!
//! A spreadsheet reads a cell anew: `3-1` becomes a date, `(5)` becomes `-5`
//! and a note that begins with a dash becomes `#NAME?`. An apostrophe before
//! such a text keeps it, there and in the saved file.

const MONTHS: [&str; 12] = [
    "january",
    "february",
    "march",
    "april",
    "may",
    "june",
    "july",
    "august",
    "september",
    "october",
    "november",
    "december",
];

/// `text` as a cell of the table.
pub(super) fn guard(text: &str) -> String {
    if text.starts_with('\'') || reads_as_value(text) {
        format!("'{text}")
    } else {
        text.to_string()
    }
}

/// The text of a cell that [`guard`] wrote or a person typed.
pub(super) fn unguard(cell: &str) -> &str {
    cell.strip_prefix('\'').unwrap_or(cell)
}

/// Whether a spreadsheet takes `text` for a number, a date, a time or a
/// formula. The rule comes from what Excel made of some 230,000 texts.
fn reads_as_value(text: &str) -> bool {
    // Full-width characters count as the plain ones.
    let plain: String = text
        .chars()
        .map(|c| match c {
            '\u{FF01}'..='\u{FF5E}' => char::from_u32(c as u32 - 0xFEE0).unwrap_or(c),
            _ => c,
        })
        .collect();
    let t = plain.trim();
    if t.eq_ignore_ascii_case("true") || t.eq_ignore_ascii_case("false") {
        return true;
    }
    if t.len() > 1 && t.starts_with(['=', '+', '-', '@']) {
        return true;
    }
    if is_plain_number(text) || !t.contains(|c: char| c.is_ascii_digit() || c == ':') {
        return false;
    }
    // Brackets belong to a number only around the whole of it.
    let inner = t.strip_prefix('(').unwrap_or(t);
    let inner = inner.strip_suffix(')').unwrap_or(inner);
    inner
        .chars()
        .all(|c| c.is_ascii_digit() || c.is_alphabetic() || " \t-/:.,%+*$₩￦\\€£¥".contains(c))
        && has_only_date_words(t)
}

/// A number written as a spreadsheet writes it, such as `21` or `1.5`.
fn is_plain_number(text: &str) -> bool {
    text.len() <= 11
        && text.starts_with(|c: char| c.is_ascii_digit())
        && text.parse::<f64>().is_ok_and(|v| v.to_string() == text)
}

/// Whether every word of `t` can stand in a number, a date or a time.
fn has_only_date_words(t: &str) -> bool {
    let chars: Vec<char> = t.chars().collect();
    let mut start = 0usize;
    chars.split(|c| !c.is_alphabetic()).all(|word| {
        let before = start.checked_sub(1).map(|i| chars[i]);
        let after = chars.get(start + word.len()).copied();
        start += word.len() + 1;
        let word = word.iter().collect::<String>().to_lowercase();
        match word.as_str() {
            "" => true,
            // 1E5, 1.5E-3
            "e" => {
                before.is_some_and(|c| c.is_ascii_digit() || c == '.')
                    && after.is_some_and(|c| c.is_ascii_digit() || matches!(c, '+' | '-'))
            }
            // 5 PM, but not the signal 5A
            "a" | "p" | "am" | "pm" => before == Some(' '),
            // 3월 1일, but not a mere 30초
            "년" | "월" | "일" | "시" | "분" | "초" | "年" | "月" | "日" | "時" | "分" | "秒" => {
                t.contains(' ')
            }
            _ => word.len() >= 3 && MONTHS.iter().any(|m| m.starts_with(&word)),
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Excel saved every one of these as something else.
    const REWRITTEN: [&str; 37] = [
        "3-1",
        "12-1",
        "1/2",
        "2026-3-1",
        "1:1000",
        "(5)",
        "007",
        "01",
        "1.50",
        "1.50 ",
        ".5",
        "5.",
        " 5",
        "5  ",
        "1E5",
        "1.5E3",
        "2**4",
        "+X2",
        "-X1",
        "=A1",
        "- 신호기 설치",
        "-(신호)",
        "true",
        "$5",
        "5 PM",
        "1 A",
        "MAR1",
        "Mar 1",
        "5-Dec",
        "Sept 5",
        "2023년 8월 8일",
        "2026年 3月 5日",
        "3시 5분",
        " : ",
        "Apr:",
        "５",
        "３-1",
    ];

    /// Excel left these alone. They are common in drawings, so they stay as
    /// they are.
    const KEPT: [&str; 21] = [
        "",
        "0",
        "21",
        "1.5",
        "4A",
        "1T",
        "3H",
        "A1",
        "10(A)",
        " 3BR",
        "[21]",
        "5(1E1)",
        "101동(상)",
        "30초",
        "-",
        "+",
        "①",
        "비고:",
        "MARK 1",
        "1층 평면도",
        "No.3",
    ];

    #[test]
    fn a_text_a_spreadsheet_would_rewrite_is_marked() {
        for text in REWRITTEN {
            assert_eq!(guard(text), format!("'{text}"));
        }
    }

    #[test]
    fn a_text_a_spreadsheet_leaves_alone_is_not_marked() {
        for text in KEPT {
            assert_eq!(guard(text), text);
        }
    }

    #[test]
    fn every_text_is_read_back_as_it_was() {
        for text in REWRITTEN
            .into_iter()
            .chain(KEPT)
            .chain(["'26.12.30", "''", "'"])
        {
            assert_eq!(unguard(&guard(text)), text);
        }
        // What a person typed without a mark is taken as it stands.
        assert_eq!(unguard("3-1"), "3-1");
    }
}
