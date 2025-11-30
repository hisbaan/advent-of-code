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
  pub mod day13;
  pub mod day14;
  pub mod day15;
  pub mod day16;
  pub mod day17;
  pub mod day18;
  pub mod day19;
  pub mod day20;
  pub mod day21;
  pub mod day22;
  pub mod day23;
  pub mod day24;
  pub mod day25;
}

use std::fs;
use std::io::Error;
use std::io::ErrorKind;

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
use days::day13::Day13;
use days::day14::Day14;
use days::day15::Day15;
use days::day16::Day16;
use days::day17::Day17;
use days::day18::Day18;
use days::day19::Day19;
use days::day20::Day20;
use days::day21::Day21;
use days::day22::Day22;
use days::day23::Day23;
use days::day24::Day24;
use days::day25::Day25;

pub trait Problem {
  fn part1(&self, input: &[String]) -> String;
  fn part2(&self, input: &[String]) -> String;
}

#[derive(Parser)]
struct Cli {
  day: usize,
  part: usize,
}

fn main() -> Result<(), std::io::Error> {
  let args = Cli::parse();
  let problem = day_to_problem(args.day).unwrap();

  let input: Vec<String> = fs::read_to_string("./temp")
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
  println!("{}", solution);
  // cli_clipboard::set_contents(solution).unwrap();

  Ok(())
}

fn day_to_problem(day: usize) -> Option<Box<dyn Problem>> {
  match day {
    1 => Some(Box::new(Day01 {})),
    2 => Some(Box::new(Day02 {})),
    3 => Some(Box::new(Day03 {})),
    4 => Some(Box::new(Day04 {})),
    5 => Some(Box::new(Day05 {})),
    6 => Some(Box::new(Day06 {})),
    7 => Some(Box::new(Day07 {})),
    8 => Some(Box::new(Day08 {})),
    9 => Some(Box::new(Day09 {})),
    10 => Some(Box::new(Day10 {})),
    11 => Some(Box::new(Day11 {})),
    12 => Some(Box::new(Day12 {})),
    13 => Some(Box::new(Day13 {})),
    14 => Some(Box::new(Day14 {})),
    15 => Some(Box::new(Day15 {})),
    16 => Some(Box::new(Day16 {})),
    17 => Some(Box::new(Day17 {})),
    18 => Some(Box::new(Day18 {})),
    19 => Some(Box::new(Day19 {})),
    20 => Some(Box::new(Day20 {})),
    21 => Some(Box::new(Day21 {})),
    22 => Some(Box::new(Day22 {})),
    23 => Some(Box::new(Day23 {})),
    24 => Some(Box::new(Day24 {})),
    25 => Some(Box::new(Day25 {})),
    _ => None,
  }
}
