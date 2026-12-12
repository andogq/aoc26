use std::{
    fmt::Display,
    io::{Read, Seek, Write},
    path::PathBuf,
    process::ExitCode,
    str::FromStr,
};

mod macros;

days! { day01, day02, day03, day04, day05, day06, day07, day08, day09, day10, day11 }

trait Output {
    fn present(self) -> String;
}
impl Output for usize {
    fn present(self) -> String {
        self.to_string()
    }
}
impl Output for isize {
    fn present(self) -> String {
        self.to_string()
    }
}
impl Output for (usize, usize) {
    fn present(self) -> String {
        let (x, y) = self;
        format!("{x},{y}")
    }
}
impl Output for String {
    fn present(self) -> String {
        self
    }
}

fn print_usage(binary: impl Display) {
    eprintln!("Usage: {binary} <command>");
    eprintln!("Commands:");
    eprintln!("  <day> - Run a day");
    eprintln!("  all - Run all days");
    eprintln!("  create <day> - Create a new day");
}

fn create(day_number: usize) -> ExitCode {
    const TEMPLATE: &str = include_str!("dayxx.rs.tmpl");

    let day_str = format!("day{day_number:02}");
    let contents = TEMPLATE.replacen("__DAY__", &day_str, 1);
    let path = PathBuf::from_str(file!())
        .unwrap()
        .with_file_name(format!("{day_str}.rs"));

    if std::fs::exists(&path).unwrap() {
        eprintln!(
            "File already exists, refusing to overwrite: {}",
            path.display()
        );
        return ExitCode::FAILURE;
    }

    println!("Writing {}", path.display());
    std::fs::write(&path, contents).unwrap();

    const MAIN_RS_PATH: &str = file!();

    let new_days = format!("{__INTERNAL__STRINGIFIED_DAYS_INPUT}, {day_str}");
    {
        let mut main_rs = std::fs::File::options()
            .read(true)
            .write(true)
            .open(MAIN_RS_PATH)
            .unwrap();
        let mut contents = String::new();
        main_rs.read_to_string(&mut contents).unwrap();
        main_rs.rewind().unwrap();
        if !contents.find(__INTERNAL__STRINGIFIED_DAYS_INPUT).is_some() {
            eprintln!("unable to inject day mod into main.rs");
            return ExitCode::FAILURE;
        }
        contents = contents.replace(__INTERNAL__STRINGIFIED_DAYS_INPUT, &new_days);
        write!(main_rs, "{contents}").unwrap();
    }
    println!("Successfully updated main.rs");

    ExitCode::SUCCESS
}

fn run(day_number: usize) -> ExitCode {
    let Some(day) = DAYS.get(day_number - 1) else {
        eprintln!("Unknown day: {day_number}");
        return ExitCode::FAILURE;
    };

    println!("Attempting day {day_number}");

    println!();
    println!("Starting part 1:");
    let part1_solution = (day.part1)(day.puzzle);
    println!("Day {day_number} part 1 solution: {part1_solution}");

    println!();
    println!("Starting part 2:");
    let part2_solution = (day.part2)(day.puzzle);
    println!("Day {day_number} part 2 solution: {part2_solution}");

    println!();
    println!("Day {day_number} answers:");
    println!("  Part 1: {part1_solution}");
    println!("  Part 2: {part2_solution}");
    println!();

    ExitCode::SUCCESS
}

fn main() -> ExitCode {
    let mut args = std::env::args();
    let binary = args.next().unwrap();

    let Some(command) = args.next() else {
        print_usage(binary);
        return ExitCode::FAILURE;
    };

    match command.as_ref() {
        "create" => {
            let Some(day) = args.next().and_then(|day| day.parse().ok()) else {
                eprintln!("Invalid or missing value for <day>");
                eprintln!();
                print_usage(binary);
                return ExitCode::FAILURE;
            };
            create(day)
        }
        day if let Ok(day) = day.parse() => run(day),
        "all" => {
            for day in 1..=DAYS.len() {
                let ExitCode::SUCCESS = run(day) else {
                    return ExitCode::FAILURE;
                };
            }
            ExitCode::SUCCESS
        }
        command => {
            eprintln!("Unknown command: {command}");
            eprintln!();
            print_usage(binary);
            ExitCode::FAILURE
        }
    }
}
