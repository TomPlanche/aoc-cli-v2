pub mod directions;
pub mod point3d;
pub mod points;

pub use directions::*;
pub use point3d::*;
pub use points::*;

pub trait Solution {
    type Input;
    type Output: std::fmt::Display;

    fn parse_input(&self, input: &str) -> Self::Input;
    fn part1(&self, input: &Self::Input) -> Self::Output;
    fn part2(&self, input: &Self::Input) -> Self::Output;

    fn solve(&self, input: &str) {
        let parsed = self.parse_input(input);

        println!("Part 1: {}", self.part1(&parsed));
        println!("Part 2: {}", self.part2(&parsed));
    }

    fn solve_timed(
        &self,
        input: &str,
    ) -> (
        std::time::Duration,
        std::time::Duration,
        std::time::Duration,
    ) {
        let (parsed, parse_time) = timed(|| self.parse_input(input));
        let (result1, time1) = timed(|| self.part1(&parsed));
        let (result2, time2) = timed(|| self.part2(&parsed));

        println!("Parse: {}ms", as_ms(parse_time));
        println!("Part 1: {} ({}ms)", result1, as_ms(time1));
        println!("Part 2: {} ({}ms)", result2, as_ms(time2));
        println!(
            "TIMING:{}:{}:{}",
            parse_time.as_micros(),
            time1.as_micros(),
            time2.as_micros()
        );

        (parse_time, time1, time2)
    }

    fn solve_part1_timed(&self, input: &str) -> (std::time::Duration, std::time::Duration) {
        let (parsed, parse_time) = timed(|| self.parse_input(input));
        let (result, elapsed) = timed(|| self.part1(&parsed));

        println!("Parse: {}ms", as_ms(parse_time));
        println!("Part 1: {} ({}ms)", result, as_ms(elapsed));
        println!(
            "TIMING_PART1:{}:{}",
            parse_time.as_micros(),
            elapsed.as_micros()
        );

        (parse_time, elapsed)
    }

    fn solve_part2_timed(&self, input: &str) -> (std::time::Duration, std::time::Duration) {
        let (parsed, parse_time) = timed(|| self.parse_input(input));
        let (result, elapsed) = timed(|| self.part2(&parsed));

        println!("Parse: {}ms", as_ms(parse_time));
        println!("Part 2: {} ({}ms)", result, as_ms(elapsed));
        println!(
            "TIMING_PART2:{}:{}",
            parse_time.as_micros(),
            elapsed.as_micros()
        );

        (parse_time, elapsed)
    }
}

/// Runs `f` and returns its result with the time it took.
pub fn timed<T>(f: impl FnOnce() -> T) -> (T, std::time::Duration) {
    let start = std::time::Instant::now();
    let result = f();
    (result, start.elapsed())
}

fn as_ms(duration: std::time::Duration) -> f64 {
    duration.as_secs_f64() * 1000.0
}

#[macro_export]
macro_rules! run_solution {
    ($solution:expr) => {{
        let args: Vec<String> = std::env::args().collect();
        let mode = args.get(1).map(String::as_str);

        let input = include_str!("../input.txt");

        match mode {
            Some("--timing") => {
                $solution.solve_timed(input);
            }
            Some("--part1") => {
                $solution.solve_part1_timed(input);
            }
            Some("--part2") => {
                $solution.solve_part2_timed(input);
            }
            _ => {
                $solution.solve(input);
            }
        }
    }};
}
