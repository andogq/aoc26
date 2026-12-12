use std::{collections::BTreeMap, fmt::Debug, ops::RangeInclusive};

enum Instruction {
    Add(isize),
    Sub(isize),
}
impl Instruction {
    fn undo(&self, n: isize) -> isize {
        match self {
            Self::Add(operand) => n - *operand,
            Self::Sub(operand) => *operand - n,
        }
    }

    fn process(&self, n: isize) -> isize {
        match self {
            Self::Add(operand) => n + *operand,
            Self::Sub(operand) => *operand - n,
        }
    }
}

enum Condition {
    Greater(isize),
    Less(isize),
    Always,
}
impl Condition {
    fn check(&self, n: isize) -> bool {
        match self {
            Condition::Greater(big) => n > *big,
            Condition::Less(small) => n < *small,
            Condition::Always => true,
        }
    }
}

pub fn part1(input: &str) -> isize {
    input
        .lines()
        .map(|line| {
            let mut toks = line.split_whitespace();
            assert_eq!(toks.next().unwrap(), "acc");
            assert_eq!(toks.next().unwrap(), "=");

            let instr = match toks.next().unwrap() {
                "acc" => {
                    // Add.
                    assert_eq!(toks.next().unwrap(), "+");
                    let num = toks.next().unwrap().parse().unwrap();
                    Instruction::Add(num)
                }
                tok if let Ok(num) = tok.parse() => {
                    // Sub.
                    assert_eq!(toks.next().unwrap(), "-");
                    assert_eq!(toks.next().unwrap(), "acc");
                    Instruction::Sub(num)
                }
                _ => unreachable!(),
            };

            let cond = match toks.next() {
                Some("if") => {
                    assert_eq!(toks.next().unwrap(), "acc");
                    let op = toks.next().unwrap();
                    let num = toks.next().unwrap().parse().unwrap();
                    match op {
                        "<" => Condition::Less(num),
                        ">" => Condition::Greater(num),
                        _ => unreachable!(),
                    }
                }
                None => Condition::Always,
                _ => unreachable!(),
            };

            (instr, cond)
        })
        .fold(2026, |acc, (instr, cond)| {
            if !cond.check(acc) {
                return acc;
            }

            instr.process(acc)
        })
}

#[derive(Clone, Debug, Default)]
struct DisjointRange {
    ranges: Vec<RangeInclusive<isize>>,
}
impl DisjointRange {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn len(&self) -> usize {
        self.ranges
            .iter()
            .map(|range| *range.end() as usize - *range.start() as usize + 1)
            .sum()
    }

    pub fn insert_range(&mut self, range: RangeInclusive<isize>) {
        dbg!(&range);
        if self.ranges.is_empty() {
            self.ranges.push(range);
            return;
        }

        let Some(start_i) = self
            .ranges
            .iter()
            .enumerate()
            .find(|(_, r)| *r.start() >= *range.start() - 1)
            .map(|(i, _)| i)
        else {
            self.ranges.push(range);
            return;
        };
        let Some(end_i) = self
            .ranges
            .iter()
            .enumerate()
            .skip(start_i)
            .find(|(_, r)| *r.end() <= *range.end() + 1)
            .map(|(i, _)| i)
            .or_else(|| (self.ranges[start_i].start() - 1 <= *range.end()).then_some(start_i))
        else {
            self.ranges.insert(start_i, range);
            return;
        };
        dbg!(start_i, end_i);

        // Range already accounted for.
        if start_i == end_i
            && self.ranges[start_i].start() <= range.start()
            && self.ranges[start_i].end() >= range.end()
        {
            return;
        }

        let start = (*range.start()).min(*self.ranges[start_i].start());
        let end = (*range.end()).max(*self.ranges[end_i].end());
        for i in (start_i..=end_i).rev() {
            self.ranges.remove(i);
        }

        // Insert new range.
        self.ranges.insert(start_i, start..=end);

        // // Try remove following range.
        // if end_i + 1 < self.ranges.len() && *self.ranges[end_i + 1].start() <= end {
        //     self.ranges[end_i + 1] = start..=*self.ranges[end_i + 1].end();
        //     self.ranges.remove(end_i);
        // }
        //
        // // Try remove preceeding range.
        // if start_i > 0 && *self.ranges[start_i - 1].end() >= start {
        //     self.ranges[start_i - 1] = *self.ranges[start_i - 1].start()..=end;
        //     self.ranges.remove(start_i);
        // }
    }

    pub fn insert(&mut self, n: isize) {
        if self.ranges.is_empty() {
            self.ranges.push(n..=n);
            return;
        }

        for (i, range) in self.ranges.iter_mut().enumerate() {
            if range.contains(&n) {
                // Number already acounted for.
                return;
            }

            if range.contains(&(n + 1)) {
                // Extend this range to include the number.
                *range = n..=*range.end();

                // Try merge with previous range.
                if i > 0 && self.ranges[i - 1].contains(&(n - 1)) {
                    self.ranges[i - 1] = *self.ranges[i - 1].start()..=*self.ranges[i].end();
                    self.ranges.remove(i);
                }

                return;
            } else if range.contains(&(n - 1)) {
                *range = *range.start()..=n;

                // Try merge with next range.
                if i + 1 < self.ranges.len() && self.ranges[i + 1].contains(&(n + 1)) {
                    self.ranges[i] = *self.ranges[i].start()..=*self.ranges[i + 1].end();
                    self.ranges.remove(i + 1);
                }

                return;
            }

            if *range.start() > n {
                self.ranges.insert(i, n..=n);
                return;
            }
        }

        self.ranges.push(n..=n);
    }

    pub fn iter(&self) -> impl Iterator<Item = isize> {
        self.ranges.iter().cloned().flatten()
    }
}

pub fn part2a(input: &str) -> usize {
    let instructions = input
        .lines()
        .map(|line| {
            let mut toks = line.split_whitespace();
            assert_eq!(toks.next().unwrap(), "acc");
            assert_eq!(toks.next().unwrap(), "=");

            let instr = match toks.next().unwrap() {
                "acc" => {
                    // Add.
                    assert_eq!(toks.next().unwrap(), "+");
                    let num = toks.next().unwrap().parse().unwrap();
                    Instruction::Add(num)
                }
                tok if let Ok(num) = tok.parse() => {
                    // Sub.
                    assert_eq!(toks.next().unwrap(), "-");
                    assert_eq!(toks.next().unwrap(), "acc");
                    Instruction::Sub(num)
                }
                _ => unreachable!(),
            };

            let cond = match toks.next() {
                Some("if") => {
                    assert_eq!(toks.next().unwrap(), "acc");
                    let op = toks.next().unwrap();
                    let num = toks.next().unwrap().parse().unwrap();
                    match op {
                        "<" => Condition::Less(num),
                        ">" => Condition::Greater(num),
                        _ => unreachable!(),
                    }
                }
                None => Condition::Always,
                _ => unreachable!(),
            };

            (instr, cond)
        })
        .rev();

    let mut space = DisjointRange::new();
    space.insert(2026);
    for (instr, condition) in instructions {
        dbg!(&space);
        for range in std::mem::take(&mut space).ranges {
            let start = *range.start();
            let end = *range.end();
            let next_start = instr.undo(start);
            let next_end = instr.undo(end);

            let next_start_check = condition.check(next_start);
            let next_end_check = condition.check(next_end);
            let pos_done = next_start_check == next_end_check;
            if next_start_check && next_end_check {
                space.insert_range(next_start.min(next_end)..=next_end.max(next_start));
            }

            let start_check = condition.check(start);
            let end_check = condition.check(end);
            let neg_done = start_check == end_check;
            if !start_check && !end_check {
                space.insert_range(start..=end);
            }

            if pos_done && neg_done {
                continue;
            }

            let mut nums = start..=end;
            while let Some(num) = nums.next() {
                let next_num = instr.undo(num);
                let next_check = condition.check(next_num);
                if !pos_done && next_check {
                    space.insert(next_num);
                }
                let check = condition.check(num);
                if !neg_done && !check {
                    space.insert(num);
                }

                if (!pos_done && next_check == next_end_check) && (!neg_done && check == end_check)
                {
                    if let Some(start) = nums.next() {
                        let next_start = instr.undo(start);
                        if next_end_check {
                            space.insert_range(next_start.min(next_end)..=next_end.max(next_start));
                        }

                        if !end_check {
                            space.insert_range(start..=end);
                        }
                    }

                    break;
                }
            }
        }

        // for num in std::mem::take(&mut space).iter() {
        //     let next_num = instr.undo(num);
        //     if condition.check(next_num) {
        //         space.insert(next_num);
        //     }
        //     if !condition.check(num) {
        //         space.insert(num);
        //     }
        // }
    }

    space.len()
}

// Starting with full range:
// 1. N
//   a: ..460 => ..508
//   b: 460.. => 460..
// 2. N
// 3. ..=1055
//   a: ..=1055 => ..=1055
//   b: 1056..  => ..=1053
// 4. ..=1568
// 5. ..=1560
//   a: ..1554      => ..1554
//   b: 1554..=1568 => 1546..=1560
// 6. 2337..
// 7. 2337..=2388
//   a: 2337..2385 => 2337..2385
//   b: 2385..     => ..=2388
// 8. 2337..2380, 2381..=2389
//   a: 2337..2380  => 2337..2380
//   b: 2380..=2388 => 2381..=2389
// 9. 2382..=2428
//   a: 2337..2380  => 2386..=2428
//   b: 2381..2382  => 2384..=2384
//   c: 2382..=2389 => 2382..=2389
// 10. 2381..=2382, 2385..=2428
//   a: 2382..=2383 => 2381..=2382
//   b: 2384..=2428 => 2385..=2428
// 11. 2386..=2428
//   a: 2381..=2382 => 2387..=2388
//   b: 2386..=2428 => 2386..=2428
// 12: 2027..=2069

fn inputs_to_produce(
    cache: &mut BTreeMap<(usize, isize), usize>,
    instructions: &[(Instruction, Condition)],
    target: isize,
) -> usize {
    if let Some(count) = cache.get(&(instructions.len(), target)) {
        return *count;
    }

    let (remaining, [(instruction, condition)]) =
        instructions.split_at(instructions.len().saturating_sub(1))
    else {
        // Base case, only one input will produce target.
        return 1;
    };

    let mut count = 0;

    // Calculate input required to produce `target`.
    let input = instruction.undo(target);

    if condition.check(input) {
        // It can only be used if it passes the condition.
        count += inputs_to_produce(cache, remaining, input);
    }

    if !condition.check(target) {
        count += inputs_to_produce(cache, remaining, target);
    }

    cache.insert((instructions.len(), target), count);

    count
}

pub fn part2b(input: &str) -> usize {
    let instructions = input
        .lines()
        .map(|line| {
            let mut toks = line.split_whitespace();
            assert_eq!(toks.next().unwrap(), "acc");
            assert_eq!(toks.next().unwrap(), "=");

            let instr = match toks.next().unwrap() {
                "acc" => {
                    // Add.
                    assert_eq!(toks.next().unwrap(), "+");
                    let num = toks.next().unwrap().parse().unwrap();
                    Instruction::Add(num)
                }
                tok if let Ok(num) = tok.parse() => {
                    // Sub.
                    assert_eq!(toks.next().unwrap(), "-");
                    assert_eq!(toks.next().unwrap(), "acc");
                    Instruction::Sub(num)
                }
                _ => unreachable!(),
            };

            let cond = match toks.next() {
                Some("if") => {
                    assert_eq!(toks.next().unwrap(), "acc");
                    let op = toks.next().unwrap();
                    let num = toks.next().unwrap().parse().unwrap();
                    match op {
                        "<" => Condition::Less(num),
                        ">" => Condition::Greater(num),
                        _ => unreachable!(),
                    }
                }
                None => Condition::Always,
                _ => unreachable!(),
            };

            (instr, cond)
        })
        .collect::<Vec<_>>();

    inputs_to_produce(&mut BTreeMap::new(), &instructions, 2026)
}

pub fn part2(input: &str) -> usize {
    let instructions = input.lines().map(|line| {
        let mut toks = line.split_whitespace();
        assert_eq!(toks.next().unwrap(), "acc");
        assert_eq!(toks.next().unwrap(), "=");

        let instr = match toks.next().unwrap() {
            "acc" => {
                // Add.
                assert_eq!(toks.next().unwrap(), "+");
                let num = toks.next().unwrap().parse().unwrap();
                Instruction::Add(num)
            }
            tok if let Ok(num) = tok.parse() => {
                // Sub.
                assert_eq!(toks.next().unwrap(), "-");
                assert_eq!(toks.next().unwrap(), "acc");
                Instruction::Sub(num)
            }
            _ => unreachable!(),
        };

        let cond = match toks.next() {
            Some("if") => {
                assert_eq!(toks.next().unwrap(), "acc");
                let op = toks.next().unwrap();
                let num = toks.next().unwrap().parse().unwrap();
                match op {
                    "<" => Condition::Less(num),
                    ">" => Condition::Greater(num),
                    _ => unreachable!(),
                }
            }
            None => Condition::Always,
            _ => unreachable!(),
        };

        (instr, cond)
    });

    /// A range, inclusive of the start and end.
    #[derive(Copy, Clone, Default, Hash, PartialEq, Eq, PartialOrd, Ord)]
    struct Range {
        start: Option<isize>,
        end: Option<isize>,
    }
    impl Range {
        fn new(start: Option<isize>, end: Option<isize>) -> Self {
            let range = Self { start, end };
            assert!(range.valid());
            range
        }

        fn contains(&self, n: isize) -> bool {
            self.start.map(|start| start <= n).unwrap_or(true)
                && self.end.map(|end| end >= n).unwrap_or(true)
        }

        fn valid(&self) -> bool {
            let (Some(start), Some(end)) = (self.start, self.end) else {
                return true;
            };
            start <= end
        }
    }
    impl Debug for Range {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            if let Some(start) = self.start {
                write!(f, "{start}")?;
            }
            write!(f, "..=")?;
            if let Some(end) = self.end {
                write!(f, "{end}")?;
            }
            Ok(())
        }
    }

    let mut ranges = BTreeMap::from_iter([(Range::default(), 1)]);
    for (instruction, condition) in instructions {
        for (mut range, multiplier) in std::mem::take(&mut ranges) {
            // Modify `range` to only cover what's impacted according to the condition.
            match condition {
                Condition::Less(ceil) => {
                    if range.start.map(|start| start >= ceil).unwrap_or(false) {
                        // Entire range will be unaffected, as it's completely after the midpoint.
                        *ranges.entry(range).or_default() += multiplier;
                        continue;
                    }

                    // Range only needs to be split if it passes the midpoint.
                    if range.end.map(|end| end >= ceil).unwrap_or(true) {
                        // Anything after `ceil` will be unchanged.
                        *ranges.entry(Range::new(Some(ceil), range.end)).or_default() += multiplier;

                        // Update this range's end to what is impacted by the instruction.
                        range.end = Some(ceil - 1);
                    }

                    assert!(range.valid());
                }
                Condition::Greater(floor) => {
                    if range.end.map(|end| end <= floor).unwrap_or(false) {
                        // Entire range will be unaffected, as it's completely before the midpoint.
                        *ranges.entry(range).or_default() += multiplier;
                        continue;
                    }

                    // Range only needs to be split if it passes the mid point.
                    if range.start.map(|start| start <= floor).unwrap_or(true) {
                        *ranges
                            .entry(Range::new(range.start, Some(floor)))
                            .or_default() += multiplier;

                        range.start = Some(floor + 1);
                    }

                    assert!(range.valid());
                }
                // Nothing needs to be done, whole range will be modified.
                Condition::Always => {}
            }

            // Apply the instruction to the range.
            let range = match instruction {
                Instruction::Add(delta) => Range::new(
                    range.start.map(|start| start + delta),
                    range.end.map(|end| end + delta),
                ),
                // Sub causes range to flip.
                Instruction::Sub(delta) => Range::new(
                    range.end.map(|end| delta - end),
                    range.start.map(|start| delta - start),
                ),
            };
            *ranges.entry(range).or_default() += multiplier;
        }
    }
    dbg!(&ranges);

    ranges
        .iter()
        .filter(|(range, _)| range.contains(2026))
        .map(|(_, count)| *count)
        .sum()
}

#[cfg(test)]
mod test {
    use rstest::rstest;

    use crate::day11::DisjointRange;

    const SAMPLE_INPUT: &str = "acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359";

    #[rstest]
    #[case(SAMPLE_INPUT, 3545)]
    fn part1(#[case] input: &str, #[case] expected: isize) {
        let answer = super::part1(input);
        assert_eq!(answer, expected);
    }

    #[rstest]
    #[case(SAMPLE_INPUT, 40)]
    fn part2(#[case] input: &str, #[case] expected: usize) {
        let answer = super::part2(input);
        assert_eq!(answer, expected);
    }

    #[test]
    fn disjoint_range_a() {
        let mut range = DisjointRange::new();
        range.insert_range(55..=56);
        dbg!(&range.ranges);
        range.insert_range(47..=48);
        dbg!(&range.ranges);
        range.insert_range(53..=54);
        dbg!(&range.ranges);
        assert_eq!(range.ranges.len(), 2);
    }
    #[test]
    fn disjoint_range_b() {
        let mut range = DisjointRange::new();
        range.insert_range(93..=93);
        dbg!(&range.ranges);
        range.insert_range(80..=80);
        dbg!(&range.ranges);
        range.insert_range(89..=90);
        dbg!(&range.ranges);
        range.insert_range(83..=84);
        dbg!(&range.ranges);
        assert_eq!(range.ranges.len(), 4);
    }

    use super::{
        Condition::{self, *},
        Instruction::{self, *},
    };

    #[rstest]
    #[case(&[], 2026, 1)]
    #[case(&[(Add(-359), Always)], 2026, 1)]
    #[case(&[(Add(-359), Always), (Add(123), Always)], 2026, 1)]
    #[case(&[(Sub(4769), Less(2385)), (Add(-359), Always)], 2026, 2)]
    fn inputs_to_produce(
        #[case] instructions: &[(Instruction, Condition)],
        #[case] target: isize,
        #[case] expected: usize,
    ) {
        use std::collections::BTreeMap;

        assert_eq!(
            super::inputs_to_produce(&mut BTreeMap::new(), instructions, target),
            expected
        );
    }
}
