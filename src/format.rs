const DIGITS: [char; 10] = ['零', '壹', '贰', '叁', '肆', '伍', '陆', '柒', '捌', '玖'];
const SMALL_UNITS: [char; 3] = ['仟', '佰', '拾'];
const SECTION_UNITS: [Option<char>; 4] = [None, Some('万'), Some('亿'), Some('万')];

pub(crate) fn format_amount(integer: u128, fraction: u8) -> String {
    let mut out = String::with_capacity(128);
    format_integer(&mut out, integer);
    out.push('元');
    format_fraction(&mut out, fraction, integer > 0, integer.is_multiple_of(10));
    out
}

fn format_integer(out: &mut String, integer: u128) {
    if integer == 0 {
        out.push(DIGITS[0]);
        return;
    }

    let mut groups = [0; 4];
    let mut len = 0;
    let mut rest = integer;
    while rest > 0 {
        groups[len] = (rest % 10_000) as u16;
        len += 1;
        rest /= 10_000;
    }

    let mut zero_gap = false;

    for index in (0..len).rev() {
        let group = groups[index];
        if group == 0 {
            zero_gap = !out.is_empty();
            continue;
        }

        if !out.is_empty() && (zero_gap || group < 1000) {
            out.push(DIGITS[0]);
        }

        format_group(out, group);
        if let Some(unit) = SECTION_UNITS[index] {
            out.push(unit);
        }
        if index == 3 && groups[2] == 0 {
            out.push('亿');
        }
        zero_gap = false;
    }
}

fn format_group(out: &mut String, group: u16) {
    let digits = [
        group / 1000 % 10,
        group / 100 % 10,
        group / 10 % 10,
        group % 10,
    ];
    let mut started = false;
    let mut zero_pending = false;

    for (index, digit) in digits.iter().enumerate() {
        if *digit == 0 {
            zero_pending |= started;
            continue;
        }

        if zero_pending {
            out.push(DIGITS[0]);
            zero_pending = false;
        }

        out.push(DIGITS[*digit as usize]);
        if let Some(unit) = SMALL_UNITS.get(index) {
            out.push(*unit);
        }
        started = true;
    }
}

fn format_fraction(out: &mut String, fraction: u8, integer_non_zero: bool, yuan_is_zero: bool) {
    let jiao = (fraction / 10) as usize;
    let fen = (fraction % 10) as usize;
    let needs_yuan_zero = integer_non_zero && yuan_is_zero;

    match (jiao, fen) {
        (0, 0) => out.push('整'),
        (0, fen) if integer_non_zero => {
            out.push(DIGITS[0]);
            out.push(DIGITS[fen]);
            out.push('分');
        }
        (0, fen) => {
            out.push(DIGITS[fen]);
            out.push('分');
        }
        (jiao, 0) => {
            if needs_yuan_zero {
                out.push(DIGITS[0]);
            }
            out.push(DIGITS[jiao]);
            out.push('角');
        }
        (jiao, fen) => {
            if needs_yuan_zero {
                out.push(DIGITS[0]);
            }
            out.push(DIGITS[jiao]);
            out.push('角');
            out.push(DIGITS[fen]);
            out.push('分');
        }
    }
}
