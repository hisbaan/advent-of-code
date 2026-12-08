use core::panic;
use regex::Regex;
use std::collections::HashSet;

use crate::Problem;

pub struct Day05 {}

impl Problem for Day05 {
  fn part1(&self, input: &[String]) -> String {
    let instrs = input[0]
      .split(' ')
      .map(|s| s.to_string())
      .collect::<Vec<String>>();

    let mut seen = HashSet::<usize>::new();

    let re_add = Regex::new(r"\[(\d)\]").unwrap();
    let re_mult = Regex::new(r"\[\*(\d)\]").unwrap();
    let re_div = Regex::new(r"\[/(\d)\]").unwrap();
    let re_repl = Regex::new(r"\[(\d)->(\d)\]").unwrap();

    let regexes = Regexes {
      re_add,
      re_mult,
      re_div,
      re_repl,
    };

    search_1(0, &mut seen, &instrs, 0, &regexes);

    return seen.iter().sum::<usize>().to_string();
  }

  fn part2(&self, input: &[String]) -> String {
    let instrs = input[0]
      .split(' ')
      .map(|s| s.to_string())
      .collect::<Vec<String>>();

    let mut seen = HashSet::<usize>::new();

    let re_add = Regex::new(r"\[(\d)\]").unwrap();
    let re_mult = Regex::new(r"\[\*(\d)\]").unwrap();
    let re_div = Regex::new(r"\[/(\d)\]").unwrap();
    let re_repl = Regex::new(r"\[(\d)->(\d)\]").unwrap();

    let regexes = Regexes {
      re_add,
      re_mult,
      re_div,
      re_repl,
    };

    search_2(0, &mut seen, &instrs, &regexes);

    return seen.iter().sum::<usize>().to_string();
  }
}

fn search_1(
  curr: usize,
  seen: &mut HashSet<usize>,
  instrs: &Vec<String>,
  depth: usize,
  regexes: &Regexes,
) {
  let re_add = Regex::new(r"\[(\d)\]").unwrap();
  let re_mult = Regex::new(r"\[\*(\d)\]").unwrap();
  let re_div = Regex::new(r"\[/(\d)\]").unwrap();
  let re_repl = Regex::new(r"\[(\d)->(\d)\]").unwrap();

  if depth == 3 {
    seen.insert(curr);
    return;
  }

  for instr in instrs {
    let val = match instr.as_str() {
      "[oct]" => {
        let oct_str = format!("{:o}", curr);
        oct_str.parse().unwrap()
      }
      "[bksp]" => curr / 10,
      s if re_add.is_match(s) => {
        let cap: usize = re_add.captures(s).unwrap()[1].parse().unwrap();
        curr * 10 + cap
      }
      s if re_mult.is_match(s) => {
        let cap: usize = re_mult.captures(s).unwrap()[1].parse().unwrap();
        curr * cap
      }
      s if re_div.is_match(s) => {
        let cap: usize = re_div.captures(s).unwrap()[1].parse().unwrap();
        curr / cap
      }
      s if re_repl.is_match(s) => {
        let caps = re_repl.captures(s).unwrap();
        let from = caps[1].to_string();
        let to = caps[2].to_string();
        curr
          .to_string()
          .replace(&from, &to)
          .parse::<usize>()
          .unwrap()
      }
      _ => {
        panic!("Invalid instruction {instr}");
      }
    };

    search_1(val, seen, instrs, depth + 1, regexes);
  }
}

struct Regexes {
  re_add: Regex,
  re_mult: Regex,
  re_div: Regex,
  re_repl: Regex,
}

fn search_2(start: usize, seen: &mut HashSet<usize>, instrs: &[String], regexes: &Regexes) {
  let mut stack = vec![start];
  seen.insert(start);

  while let Some(curr) = stack.pop() {
    for instr in instrs {
      let val = match instr.as_str() {
        "[oct]" => {
          let temp = format!("{:o}", curr).parse().unwrap();
          if temp > 9999 { curr } else { temp }
        }
        "[bksp]" => curr / 10,
        s if regexes.re_add.is_match(s) => {
          let cap: usize = regexes.re_add.captures(s).unwrap()[1].parse().unwrap();
          let temp = curr * 10 + cap;
          if temp > 9999 { curr } else { temp }
        }
        s if regexes.re_mult.is_match(s) => {
          let cap: usize = regexes.re_mult.captures(s).unwrap()[1].parse().unwrap();
          let temp = curr * cap;
          if temp > 9999 { curr } else { temp }
        }
        s if regexes.re_div.is_match(s) => {
          let cap: usize = regexes.re_div.captures(s).unwrap()[1].parse().unwrap();
          curr / cap
        }
        s if regexes.re_repl.is_match(s) => {
          let caps = regexes.re_repl.captures(s).unwrap();
          curr
            .to_string()
            .replace(&caps[1], &caps[2])
            .parse::<usize>()
            .unwrap()
        }
        _ => panic!("Invalid instruction {instr}"),
      };

      if seen.insert(val) {
        stack.push(val);
      }
    }
  }
}

#[test]
fn part_1_example() {
  let input = &["[9] [*9] [/2] [1->9] [oct] [bksp]"].map(String::from);
  assert_eq!((Day05 {}).part1(input), "4268");
}

#[test]
fn part_2_example() {
  let input = &["[9] [*9] [/2] [1->9] [oct] [bksp]"].map(String::from);
  assert_eq!((Day05 {}).part2(input), "35332647");
}
