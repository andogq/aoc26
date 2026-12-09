pub type Part = fn(&str) -> String;

pub struct Day {
    pub part1: Part,
    pub part2: Part,
    pub puzzle: &'static str,
}

#[macro_export]
macro_rules! wrap_part {
    ($part:path) => {{
        fn wrapped(input: &str) -> String {
            let result = $part(input);
            <_ as $crate::Output>::present(result)
        }

        wrapped
    }};
}

#[macro_export]
macro_rules! days {
    (@entry { $($modules:ident),* $(,)? }) => {
        $(mod $modules;)*

        const DAYS: &'static [$crate::macros::Day] = &[
            $($crate::macros::Day {
                part1: $crate::wrap_part!($crate::$modules::part1),
                part2: $crate::wrap_part!($crate::$modules::part2),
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
