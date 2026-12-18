/// Fullwidth ASCII -> halfwidth, common TW CJK variant unification,
/// lowercase ASCII, drop punctuation noise, collapse whitespace.
pub fn normalize_cjk(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut prev_space = true;

    for ch in input.chars() {
        let c = match ch {
            // Fullwidth space -> ASCII space
            '\u{3000}' => ' ',
            // Fullwidth ASCII !..~ -> halfwidth
            '\u{FF01}'..='\u{FF5E}' => char::from_u32(ch as u32 - 0xFEE0).unwrap_or(ch),
            // Common Taiwan Traditional variant unification
            '臺' => '台',
            '啓' => '啟',
            '峯' => '峰',
            '滙' => '匯',
            '舘' => '館',
            '羣' => '群',
            '裏' => '裡',
            '衞' => '衛',
            '衆' => '眾',
            '牀' => '床',
            '敎' => '教',
            '綫' => '線',
            '麪' | '麵' => '麵',
            other => other,
        };

        if c.is_whitespace() {
            if !prev_space {
                out.push(' ');
                prev_space = true;
            }
            continue;
        }
        // Keep CJK, alphanumeric, and '-'
        if c.is_alphanumeric() || c == '-' {
            for lc in c.to_lowercase() {
                out.push(lc);
            }
            prev_space = false;
        }
    }
    if out.ends_with(' ') {
        out.pop();
    }
    out
}

/// Normalize Taiwan company name by stripping parenthetical notes and common legal suffixes.
pub fn normalize_tw_company(name: &str) -> String {
    // Strip parenthetical segments like (股) or （台北分公司） before normalization
    let mut stripped = String::with_capacity(name.len());
    let mut depth = 0i32;
    for ch in name.chars() {
        match ch {
            '(' | '（' | '[' | '【' => depth += 1,
            ')' | '）' | ']' | '】' => depth = (depth - 1).max(0),
            _ if depth == 0 => stripped.push(ch),
            _ => {}
        }
    }
    let mut s = normalize_cjk(&stripped).replace(' ', "");
    const SUFFIXES: &[&str] = &[
        "股份有限公司",
        "無限公司",
        "兩合公司",
        "有限公司",
        "企業有限公司",
        "科技有限公司",
        "實業有限公司",
        "企業社",
        "工作室",
        "商行",
        "公司",
        "co.,ltd.",
        "coltd",
        "inc",
        "corp",
        "ltd",
    ];
    let mut changed = true;
    while changed {
        changed = false;
        for &suf in SUFFIXES {
            if s.ends_with(suf) && s.len() > suf.len() {
                s.truncate(s.len() - suf.len());
                changed = true;
                break;
            }
        }
    }
    s
}

fn zh_num_to_u32(s: &str) -> Option<u32> {
    if s.is_empty() {
        return None;
    }
    let digit = |c: char| -> Option<u32> {
        match c {
            '〇' | '零' => Some(0),
            '一' | '壹' => Some(1),
            '二' | '貳' | '兩' => Some(2),
            '三' | '參' => Some(3),
            '四' | '肆' => Some(4),
            '五' | '伍' => Some(5),
            '六' | '陸' => Some(6),
            '七' | '柒' => Some(7),
            '八' | '捌' => Some(8),
            '九' | '玖' => Some(9),
            _ => None,
        }
    };
    let mut total = 0u32;
    let mut cur = 0u32;
    let mut saw_unit = false;
    for ch in s.chars() {
        if let Some(d) = digit(ch) {
            cur = d;
        } else {
            let mult = match ch {
                '十' | '拾' => 10,
                '百' | '佰' => 100,
                '千' | '仟' => 1000,
                _ => return None,
            };
            saw_unit = true;
            if cur == 0 {
                cur = 1;
            }
            total += cur * mult;
            cur = 0;
        }
    }
    if saw_unit {
        Some(total + cur)
    } else {
        // Pure positional Chinese digits like 二五 -> 25
        let mut val = 0u32;
        for ch in s.chars() {
            val = val * 10 + digit(ch)?;
        }
        Some(val)
    }
}

fn is_zh_num_char(c: char) -> bool {
    matches!(
        c,
        '〇' | '零' | '一' | '壹' | '二' | '貳' | '兩' | '三' | '參' | '四' | '肆'
            | '五' | '伍' | '六' | '陸' | '七' | '柒' | '八' | '捌' | '九' | '玖'
            | '十' | '拾' | '百' | '佰' | '千' | '仟'
    )
}

/// Normalize Taiwan address: CJK unification, Chinese numerals before 段/巷/弄/號/樓 -> Arabic,
/// 'F' after digits -> '樓', '之' between numbers -> '-'.
pub fn normalize_tw_address(addr: &str) -> String {
    let base = normalize_cjk(addr).replace(' ', "");
    let chars: Vec<char> = base.chars().collect();
    let mut out = String::with_capacity(base.len());
    let mut i = 0usize;

    while i < chars.len() {
        if is_zh_num_char(chars[i]) {
            let start = i;
            while i < chars.len() && is_zh_num_char(chars[i]) {
                i += 1;
            }
            let unit_follows = i < chars.len()
                && matches!(chars[i], '段' | '巷' | '弄' | '號' | '樓' | '室' | '鄰' | '之');
            let seg: String = chars[start..i].iter().collect();
            if unit_follows || out.ends_with('-') {
                if let Some(n) = zh_num_to_u32(&seg) {
                    out.push_str(&n.to_string());
                    continue;
                }
            }
            out.push_str(&seg);
            continue;
        }
        if chars[i] == '之'
            && out.chars().last().is_some_and(|c| c.is_ascii_digit() || c == '樓')
            && i + 1 < chars.len()
            && (chars[i + 1].is_ascii_digit() || is_zh_num_char(chars[i + 1]))
        {
            out.push('-');
            i += 1;
            continue;
        }
        if chars[i] == 'f' && out.chars().last().is_some_and(|c| c.is_ascii_digit()) {
            out.push('樓');
            i += 1;
            continue;
        }
        out.push(chars[i]);
        i += 1;
    }
    out
}

/// Official Taiwan 8-digit Unified Business Number (統一編號) validator,
/// including the 2023 Ministry of Finance rule (divisible by 5, and 7th digit == 7 fallback).
pub fn tw_tax_id_valid(tax_id: &str) -> bool {
    let s = tax_id.trim();
    if s.len() != 8 || !s.bytes().all(|b| b.is_ascii_digit()) {
        return false;
    }
    const WEIGHTS: [u32; 8] = [1, 2, 1, 2, 1, 2, 4, 1];
    let digits: Vec<u32> = s.bytes().map(|b| (b - b'0') as u32).collect();
    let mut sum = 0u32;
    for (&d, &w) in digits.iter().zip(WEIGHTS.iter()) {
        let prod = d * w;
        sum += (prod / 10) + (prod % 10);
    }
    if sum % 5 == 0 {
        return true;
    }
    digits[6] == 7 && (sum + 1) % 5 == 0
}

/// Official Taiwan 10-char National ID (身分證字號) & new-format Resident Certificate (新式統一證號) validator.
pub fn tw_national_id_valid(id: &str) -> bool {
    let s = id.trim().to_ascii_uppercase();
    let b = s.as_bytes();
    if b.len() != 10 {
        return false;
    }
    let area = match b[0] {
        b'A' => 10, b'B' => 11, b'C' => 12, b'D' => 13, b'E' => 14, b'F' => 15,
        b'G' => 16, b'H' => 17, b'I' => 34, b'J' => 18, b'K' => 19, b'L' => 20,
        b'M' => 21, b'N' => 22, b'O' => 35, b'P' => 23, b'Q' => 24, b'R' => 25,
        b'S' => 26, b'T' => 27, b'U' => 28, b'V' => 29, b'W' => 32, b'X' => 30,
        b'Y' => 31, b'Z' => 33,
        _ => return false,
    };
    // 2nd char: 1/2 (citizen) or 8/9 (new resident ID)
    if !matches!(b[1], b'1' | b'2' | b'8' | b'9') {
        return false;
    }
    if !b[2..].iter().all(|c| c.is_ascii_digit()) {
        return false;
    }
    let mut total = (area / 10) + (area % 10) * 9;
    let weights = [8u32, 7, 6, 5, 4, 3, 2, 1, 1];
    for (i, &w) in weights.iter().enumerate() {
        total += ((b[i + 1] - b'0') as u32) * w;
    }
    total % 10 == 0
}
