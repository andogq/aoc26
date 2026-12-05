use std::{
    collections::{BTreeSet, VecDeque},
    str::FromStr,
};

fn to_octal(value: usize) -> usize {
    (0..=value.checked_ilog(8).unwrap_or(0))
        .map(|i|
            // Determine the base-8 digit
            ((value / 8usize.pow(i)) % 8)
            // Shift it into a base-10 position
            * 10usize.pow(i))
        .sum()
}

#[derive(Clone, Debug)]
enum Key {
    Num(usize),
    Mul(usize),
    Div(usize),
    Map { from: usize, to: usize },
    Oct,
    Bksp,
    Nop,
}
impl Key {
    fn push(&self, value: usize) -> usize {
        match self {
            Self::Num(num) => (value * 10) + *num,
            Self::Mul(num) => value * *num,
            Self::Div(num) => value / *num,
            Self::Map { from, to } => {
                (0..=value.checked_ilog10().unwrap_or(0))
                    .map(|i| 10usize.pow(i))
                    .map(|pow| {
                        // Extract the digit
                        let digit = (value / pow) % 10;
                        // Swap out the digit, if needed.
                        let digit = if digit == *from { *to } else { digit };

                        digit * pow
                    })
                    .sum()
            }
            Self::Oct => to_octal(value),
            Self::Bksp => value / 10,
            Self::Nop => value,
        }
    }
}
impl FromStr for Key {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match &s[1..s.len() - 1] {
            "oct" => Ok(Self::Oct),
            "bksp" => Ok(Self::Bksp),
            n if let Ok(n) = n.parse() => Ok(Self::Num(n)),
            n if let Some((from, to)) = n.split_once("->")
                && let (Ok(from), Ok(to)) = (from.parse(), to.parse()) =>
            {
                Ok(Self::Map { from, to })
            }
            n if n.starts_with('*')
                && let Ok(n) = n[1..].parse() =>
            {
                Ok(Self::Mul(n))
            }
            n if n.starts_with('/')
                && let Ok(n) = n[1..].parse() =>
            {
                Ok(Self::Div(n))
            }
            n => panic!("invalid key {n}"),
        }
    }
}

pub fn part1(input: &str) -> usize {
    let keys: Vec<_> = input
        .split_whitespace()
        .map(|key| Key::from_str(key).unwrap())
        .chain([Key::Nop])
        .collect();

    let mut results = BTreeSet::new();
    for key_a in &keys {
        let value = key_a.push(0);
        for key_b in &keys {
            let value = key_b.push(value);
            for key_c in &keys {
                let value = key_c.push(value);
                results.insert(value);
            }
        }
    }

    results.into_iter().sum()
}

pub fn part2(input: &str) -> usize {
    let keys: Vec<_> = input
        .split_whitespace()
        .map(|key| Key::from_str(key).unwrap())
        .collect();

    let mut results = BTreeSet::new();
    let mut search = VecDeque::from_iter([0]);
    while let Some(value) = search.pop_front() {
        for key in &keys {
            let result = key.push(value);
            if result == value || result > 9999 || results.contains(&result) {
                continue;
            }
            results.insert(result);
            search.push_back(result);
        }
    }
    results.into_iter().sum()
}

#[cfg(test)]
mod test {
    use rstest::rstest;

    use crate::day05::{Key, to_octal};

    const SAMPLE_INPUT: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    #[rstest]
    #[case(SAMPLE_INPUT, 4268)]
    fn part1(#[case] input: &str, #[case] expected: usize) {
        let answer = super::part1(input);
        assert_eq!(answer, expected);
    }

    #[rstest]
    #[case(&[Key::Num(9), Key::Mul(9), Key::Bksp], 8)]
    #[case(&[Key::Num(9), Key::Map { from: 9, to: 1 }], 1)]
    fn press_keys(#[case] keys: &[Key], #[case] expected: usize) {
        let mut value = 0;
        for key in keys {
            value = key.push(value);
        }
        assert_eq!(value, expected);
    }

    #[rstest]
    #[case(1234, 2322)]
    fn octal(#[case] value: usize, #[case] expected: usize) {
        assert_eq!(to_octal(value), expected);
    }

    #[rstest]
    #[case(SAMPLE_INPUT, 35332647)]
    fn part2(#[case] input: &str, #[case] expected: usize) {
        let answer = super::part2(input);
        assert_eq!(answer, expected);
    }
}
