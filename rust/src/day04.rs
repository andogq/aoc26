#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
enum Bar {
    Unknown = 0,
    Red = 1,
    Orange = 2,
    Yellow = 3,
    Green = 4,
    Blue = 5,
    Violet = 6,
}
impl Bar {
    pub const BITS: usize = 3;
    pub const MASK: usize = 2usize.pow(Self::BITS as u32) - 1;
    pub const BARS_PER_USIZE: usize = usize::BITS as usize / Self::BITS;
    pub const LUT: [Self; 7] = [
        Self::Unknown,
        Self::Red,
        Self::Orange,
        Self::Yellow,
        Self::Green,
        Self::Blue,
        Self::Violet,
    ];
}
impl TryFrom<char> for Bar {
    type Error = char;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            '?' => Ok(Self::Unknown),
            'r' => Ok(Self::Red),
            'o' => Ok(Self::Orange),
            'y' => Ok(Self::Yellow),
            'g' => Ok(Self::Green),
            'b' => Ok(Self::Blue),
            'v' => Ok(Self::Violet),
            c => Err(c),
        }
    }
}

#[derive(Clone, Debug)]
struct Location {
    page: usize,
    bar: usize,
    bit: usize,
}
impl Location {
    pub fn new(i: usize) -> Self {
        let page = i / Bar::BARS_PER_USIZE;
        let bar = i % Bar::BARS_PER_USIZE;
        let bit = bar * Bar::BITS;

        Self { page, bar, bit }
    }

    #[inline]
    pub fn mask(&self) -> usize {
        Bar::MASK << self.bit
    }
}

#[derive(Clone, Debug, Default)]
struct Barcode {
    pages: Vec<usize>,
    bars_in_last_page: usize,
}
impl Barcode {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn len(&self) -> usize {
        (self.pages.len().saturating_sub(1) * Bar::BARS_PER_USIZE) + self.bars_in_last_page
    }

    pub fn set(&mut self, i: usize, bar: Bar) {
        let location = Location::new(i);

        // Pad out internal representation if required.
        if location.page >= self.pages.len() {
            self.pages
                .extend(std::iter::repeat_n(0, 1 + location.page - self.pages.len()));
        }

        if location.page == self.pages.len() - 1 {
            self.bars_in_last_page = self.bars_in_last_page.max(location.bar + 1);
        }

        let page = &mut self.pages[location.page];

        // Clear target bits.
        *page ^= *page & location.mask();

        // Set the bits.
        *page |= (bar as u8 as usize) << location.bit;
    }

    pub fn get(&self, i: usize) -> Option<Bar> {
        let location = Location::new(i);
        if location.page >= self.pages.len()
            || (location.page == self.pages.len() - 1 && location.bar >= self.bars_in_last_page)
        {
            return None;
        }

        let page = self.pages[location.page];
        let lookup = (page & location.mask()) >> location.bit;
        Some(Bar::LUT[lookup])
    }

    pub fn iter(&self) -> impl Iterator<Item = Bar> {
        (0..self.len()).flat_map(|i| self.get(i))
    }
}
impl<S> From<S> for Barcode
where
    S: IntoIterator<Item = char>,
{
    fn from(value: S) -> Self {
        value
            .into_iter()
            .map(|c| Bar::try_from(c).unwrap())
            .enumerate()
            .fold(Self::new(), |mut barcode, (i, c)| {
                barcode.set(i, c);
                barcode
            })
    }
}

fn solve_barcode(barcode: Barcode) -> usize {
    'instruction_count: for instruction_count in 1..barcode.len() {
        let mut instructions = vec![None; instruction_count];

        for (i, bar) in barcode.iter().enumerate() {
            if bar == Bar::Unknown {
                // This char doesn't matter, try the next one.
                continue;
            }

            let instruction_i = i % instruction_count;
            if *instructions[instruction_i].get_or_insert(bar) != bar {
                // Char must match it's position in the barcode.
                continue 'instruction_count;
            }
        }

        return instruction_count;
    }

    barcode.len()
}

pub fn part1(input: &str) -> usize {
    input
        .trim()
        .lines()
        .map(|line| Barcode::from(line.chars()))
        .map(solve_barcode)
        .sum()
}

pub fn part2(input: &str) -> usize {
    solve_barcode(Barcode::from(input.chars().filter(|c| !c.is_whitespace())))
}

#[cfg(test)]
mod test {
    use rstest::rstest;

    const SAMPLE_INPUT: &str = "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";

    #[rstest]
    #[case("rgbrgbrgbr", 3)]
    #[case("?rv", 2)]
    #[case("o??v???y", 5)]
    #[case("??bg?v??", 4)]
    #[case("??b?????", 1)]
    #[case("???", 1)]
    #[case(SAMPLE_INPUT, 16)]
    fn part1(#[case] input: &str, #[case] expected: usize) {
        let answer = super::part1(input);
        assert_eq!(answer, expected);
    }

    const PART2_SAMPLE: &str = "rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r";

    #[rstest]
    #[case(PART2_SAMPLE, 16)]
    fn part2(#[case] input: &str, #[case] expected: usize) {
        let answer = super::part2(input);
        assert_eq!(answer, expected);
    }

    mod barcode {
        use crate::day04::*;

        use super::*;

        #[rstest]
        #[case(Bar::Unknown)]
        #[case(Bar::Red)]
        #[case(Bar::Orange)]
        #[case(Bar::Yellow)]
        #[case(Bar::Green)]
        #[case(Bar::Blue)]
        #[case(Bar::Violet)]
        fn identity(
            #[values(0, 1, 4, Bar::BARS_PER_USIZE, Bar::BARS_PER_USIZE + 1, Bar::BARS_PER_USIZE * 4)]
            i: usize,
            #[case] bar: Bar,
        ) {
            let mut barcode = Barcode::new();

            barcode.set(i, bar);
            assert_eq!(barcode.len(), i + 1);
            assert_eq!(barcode.get(i).unwrap(), bar);
        }

        #[rstest]
        fn iter_empty() {
            let barcode = Barcode::new();
            assert_eq!(barcode.len(), 0);
            assert!(barcode.iter().next().is_none());
        }

        #[rstest]
        fn iter_dense() {
            let mut barcode = Barcode::new();

            barcode.set(0, Bar::Red);
            barcode.set(1, Bar::Orange);
            barcode.set(2, Bar::Yellow);
            barcode.set(3, Bar::Green);
            barcode.set(4, Bar::Blue);
            barcode.set(5, Bar::Violet);
            barcode.set(6, Bar::Unknown);

            assert_eq!(barcode.len(), 7);

            let mut iter = barcode.iter();
            assert_eq!(iter.next().unwrap(), Bar::Red);
            assert_eq!(iter.next().unwrap(), Bar::Orange);
            assert_eq!(iter.next().unwrap(), Bar::Yellow);
            assert_eq!(iter.next().unwrap(), Bar::Green);
            assert_eq!(iter.next().unwrap(), Bar::Blue);
            assert_eq!(iter.next().unwrap(), Bar::Violet);
            assert_eq!(iter.next().unwrap(), Bar::Unknown);
            assert!(iter.next().is_none());
        }
    }
}
