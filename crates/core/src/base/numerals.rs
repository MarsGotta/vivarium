//! Roman numerals, written and read. None goes past C when it is read: D and M would make numbers of words.

const ROMAN: [(u32, &str); 13] = [
    (1000, "M"),
    (900, "CM"),
    (500, "D"),
    (400, "CD"),
    (100, "C"),
    (90, "XC"),
    (50, "L"),
    (40, "XL"),
    (10, "X"),
    (9, "IX"),
    (5, "V"),
    (4, "IV"),
    (1, "I"),
];

/// The Roman numeral for `number`; numbers a Roman numeral cannot write stay in digits.
#[must_use]
pub fn roman(number: u32) -> String {
    if number == 0 || number >= 4000 {
        return number.to_string();
    }
    let mut left = number;
    let mut out = String::new();
    for (value, symbol) in ROMAN {
        while left >= value {
            out.push_str(symbol);
            left -= value;
        }
    }
    out
}

/// What the letters of a numeral up to C add up to, in either case and however they were put together: a
/// heading of a manuscript that counts «IIII» means four.
pub(crate) fn roman_value(text: &str) -> Option<u32> {
    let (mut total, mut largest) = (0_i64, 0);
    for letter in text.chars().rev() {
        let value = match letter.to_ascii_uppercase() {
            'I' => 1,
            'V' => 5,
            'X' => 10,
            'L' => 50,
            'C' => 100,
            _ => return None,
        };
        if value < largest {
            total -= value;
        } else {
            total += value;
            largest = value;
        }
    }
    u32::try_from(total).ok().filter(|total| *total > 0)
}

/// The same, only of a numeral written as it should be, in capitals: for running text, where «IIII» or «VX» is
/// not a number.
pub(crate) fn exact_roman_value(text: &str) -> Option<u32> {
    roman_value(text).filter(|value| roman(*value) == text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_numeral_written_is_read_back_and_only_the_loose_reader_takes_a_loose_one() {
        for number in 1..400 {
            let written = roman(number);
            assert_eq!(exact_roman_value(&written), Some(number), "{written}");
            assert_eq!(roman_value(&written.to_lowercase()), Some(number));
        }
        assert_eq!((roman(0), roman(4000)), ("0".into(), "4000".into()));
        for (loose, meant) in [("IIII", 4), ("xiix", 18), ("iv", 4)] {
            assert_eq!(roman_value(loose), Some(meant));
            assert_eq!(exact_roman_value(loose), None);
        }
        for none in ["", "MI", "DI", "uno", "4"] {
            assert_eq!(roman_value(none), None, "{none}");
        }
    }
}
