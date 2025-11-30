use regex::Regex;

use crate::Problem;

pub struct Day13 {}

impl Problem for Day13 {
  fn part1(&self, input: &[String]) -> String {
    let mut i = 0;
    let mut puzzles: Vec<Puzzle> = Vec::new();
    while i < input.len() {
      let buttons = Regex::new(r"X\+(\d+), Y\+(\d+)").unwrap();
      let (_, [ax, ay]) = buttons.captures(&input[i]).unwrap().extract();
      let (_, [bx, by]) = buttons.captures(&input[i + 1]).unwrap().extract();
      let prize = Regex::new(r"X=(\d+), Y=(\d+)").unwrap();
      let (_, [px, py]) = prize.captures(&input[i + 2]).unwrap().extract();

      puzzles.push(Puzzle {
        a: (ax.parse::<usize>().unwrap(), ay.parse::<usize>().unwrap()),
        b: (bx.parse::<usize>().unwrap(), by.parse::<usize>().unwrap()),
        prize: (px.parse::<usize>().unwrap(), py.parse::<usize>().unwrap()),
      });

      i = i + 4;
    }

    let mut total = 0;
    for puzzle in puzzles {
      let mut cost: Vec<usize> = Vec::new();
      for i in 0..101 {
        for j in 0..101 {
          let position_x = puzzle.a.0 * i + puzzle.b.0 * j;
          let position_y = puzzle.a.1 * i + puzzle.b.1 * j;
          if position_x == puzzle.prize.0 && position_y == puzzle.prize.1 {
            cost.push(i * 3 + j);
          }
        }
      }
      if let Some(val) = cost.iter().min() {
        total += val;
      }
    }

    return total.to_string();
  }

  fn part2(&self, input: &[String]) -> String {
    let mut i = 0;
    let mut puzzles: Vec<Puzzle> = Vec::new();
    while i < input.len() {
      let buttons = Regex::new(r"X\+(\d+), Y\+(\d+)").unwrap();
      let (_, [ax, ay]) = buttons.captures(&input[i]).unwrap().extract();
      let (_, [bx, by]) = buttons.captures(&input[i + 1]).unwrap().extract();
      let prize = Regex::new(r"X=(\d+), Y=(\d+)").unwrap();
      let (_, [px, py]) = prize.captures(&input[i + 2]).unwrap().extract();

      puzzles.push(Puzzle {
        a: (ax.parse::<usize>().unwrap(), ay.parse::<usize>().unwrap()),
        b: (bx.parse::<usize>().unwrap(), by.parse::<usize>().unwrap()),
        prize: (
          px.parse::<usize>().unwrap() + 10000000000000,
          py.parse::<usize>().unwrap() + 10000000000000,
        ),
      });

      i = i + 4;
    }

    let mut total = 0;
    for puzzle in puzzles {
      let p0 = puzzle.prize.0 as f64;
      let p1 = puzzle.prize.1 as f64;
      let a0 = puzzle.a.0 as f64;
      let a1 = puzzle.a.1 as f64;
      let b0 = puzzle.b.0 as f64;
      let b1 = puzzle.b.1 as f64;
      let b = (p0 - (a0 * p1) / a1) / ((-1.0 * a0 * b1) / a1 + b0);
      let a = (p1 - (b1 * b)) / a1;
      if (a - a.floor() > 0.99 || a - a.floor() < 0.001)
        && (b - b.floor() > 0.99 || b - b.floor() < 0.001)
      {
        total += 3 * a.round() as usize + b.round() as usize;
      }
    }

    return total.to_string();
  }
}

struct Puzzle {
  a: (usize, usize),
  b: (usize, usize),
  prize: (usize, usize),
}
