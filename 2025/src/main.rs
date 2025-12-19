mod days {
  pub mod day01;
  pub mod day02;
  pub mod day03;
  pub mod day04;
  pub mod day05;
  pub mod day06;
  pub mod day07;
  pub mod day08;
  pub mod day09;
  pub mod day10;
  pub mod day11;
  pub mod day12;
}

use std::fs;
use std::io::Error;
use std::io::ErrorKind;
use std::thread;
use std::time::Duration;

use clap::ArgAction;
use clap::Parser;
use days::day01::Day01;
use days::day02::Day02;
use days::day03::Day03;
use days::day04::Day04;
use days::day05::Day05;
use days::day06::Day06;
use days::day07::Day07;
use days::day08::Day08;
use days::day09::Day09;
use days::day10::Day10;
use days::day11::Day11;
use days::day12::Day12;

pub trait Problem {
  fn part1(&self, input: &[String]) -> String;
  fn part2(&self, input: &[String]) -> String;
}

#[derive(Parser)]
struct Cli {
  day: usize,
  part: usize,
  #[arg(short, long, action = ArgAction::SetTrue)]
  test: Option<bool>,
  #[arg(short, long, action = ArgAction::SetTrue)]
  clipboard: Option<bool>,
}

fn main() -> Result<(), std::io::Error> {
  let args = Cli::parse();

  let problem = day_to_problem(args.day).unwrap();

  let input_path: String = if args.test.unwrap_or(false) {
    "./test".to_string()
  } else {
    "./input".to_string()
  };

  let input: Vec<String> = fs::read_to_string(input_path)
    .unwrap()
    .lines()
    .map(String::from)
    .collect();

  let result = match args.part {
    1 => Some(problem.part1(&input)),
    2 => Some(problem.part2(&input)),
    _ => None,
  };

  if result.is_none() {
    return Err(Error::new(ErrorKind::NotFound, "invalid part number"));
  }

  let solution = result.unwrap();
  if args.clipboard.unwrap_or(false) {
    println!("solution coppied to clipboard");
    cli_clipboard::set_contents(solution.to_owned()).unwrap();
    thread::sleep(Duration::from_millis(10));
  } else {
    println!("{}", solution);
  }

  Ok(())
}

fn day_to_problem(day: usize) -> Option<Box<dyn Problem>> {
  match day {
    01 => Some(Box::new(Day01 {})),
    02 => Some(Box::new(Day02 {})),
    03 => Some(Box::new(Day03 {})),
    04 => Some(Box::new(Day04 {})),
    05 => Some(Box::new(Day05 {})),
    06 => Some(Box::new(Day06 {})),
    07 => Some(Box::new(Day07 {})),
    08 => Some(Box::new(Day08 {})),
    09 => Some(Box::new(Day09 {})),
    10 => Some(Box::new(Day10 {})),
    11 => Some(Box::new(Day11 {})),
    12 => Some(Box::new(Day12 {})),
    _ => None,
  }
}
