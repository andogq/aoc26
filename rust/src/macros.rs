pub type Part = fn(&str) -> usize;

pub struct Day {
    pub part1: Part,
    pub part2: Part,
    pub puzzle: &'static str,
}

#[macro_export]
macro_rules! days {
    (@entry { $($modules:ident),* $(,)? }) => {
        $(mod $modules;)*

        const DAYS: &'static [$crate::macros::Day] = &[
            $($crate::macros::Day {
                part1: $crate::$modules::part1,
                part2: $crate::$modules::part2,
                puzzle: include_str!(concat!("../../data/", stringify!($modules), ".puzzle.txt")),
            },)*
        ];
    };

    ($($input:tt)*) => {
        $crate::days!(@entry { $($input)* });

        #[allow(unused)]
        #[doc(hidden)]
        #[allow(non_upper_case_globals)]
        const __INTERNAL__STRINGIFIED_DAYS_INPUT: &str = stringify!($($input)*);
    };
}

#[macro_export]
macro_rules! puzzle_sample {
    ($day:ident) => {
        include_str!(concat!("../../data/", stringify!($day), ".sample.txt"))
    };
}
