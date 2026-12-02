use std::collections::HashMap;

use crate::Problem;

pub struct Day02 {}

impl Problem for Day02 {
  fn part1(&self, input: &[String]) -> String {
    let mut distance = 0;
    let mut curr = 0;

    let instrs = input[0].chars().collect::<Vec<char>>();

    for instr in instrs {
      let instr_num = color_to_num(instr);

      let travelled = if curr == instr_num {
        6
      } else if curr > instr_num {
        6 - (curr - instr_num)
      } else {
        instr_num - curr
      };

      distance += travelled;
      // println!("{curr} -> {instr} = {travelled}");
      curr = instr_num;
    }

    return distance.to_string();
  }

  fn part2(&self, input: &[String]) -> String {
    // build frequency map
    let mut instrs = HashMap::<char, i32>::new();
    for instr in input[0].chars() {
      *instrs.entry(instr).or_insert(0) += 1;
    }

    let mut distance = 0;
    let mut curr = 0;

    while instrs.len() > 0 {
      let instr = pick_optimal_instr(curr, &instrs);
      let instr_num = color_to_num(instr);

      // take instr from instrs bag, if 1 (or less), remove key
      let instr_count = instrs.get(&instr).unwrap();
      if *instr_count == 1 {
        instrs.remove(&instr);
      } else {
        *instrs.entry(instr).or_insert(0) -= 1;
      }

      let travelled = if curr == instr_num {
        6
      } else if curr > instr_num {
        6 - (curr - instr_num)
      } else {
        instr_num - curr
      };

      distance += travelled;
      // println!("{curr} -> {instr} = {travelled}");
      curr = instr_num;
    }

    return distance.to_string();
  }
}

#[test]
fn part_1_roygbv() {
  let input = &["roygbv"].map(String::from);
  assert_eq!((Day02 {}).part1(input), "11");
}

#[test]
fn part_1_obbvb() {
  let input = &["obbvb"].map(String::from);
  assert_eq!((Day02 {}).part1(input), "16");
}

#[test]
fn part_1_vbgyor() {
  let input = &["vbgyor"].map(String::from);
  assert_eq!((Day02 {}).part1(input), "30");
}

#[test]
fn part_1_vvvvvv() {
  let input = &["vvvvvv"].map(String::from);
  assert_eq!((Day02 {}).part1(input), "35");
}

#[test]
fn part_2_rybryb() {
  let input = &["rybryb"].map(String::from);
  assert_eq!((Day02 {}).part2(input), "32");
}

#[test]
fn part_2_vrvbvg() {
  let input = &["vrvbvg"].map(String::from);
  assert_eq!((Day02 {}).part2(input), "33");
}

#[test]
fn part_2_groobyyoyo() {
  let input = &["groovyyoyo"].map(String::from);
  assert_eq!((Day02 {}).part2(input), "55");
}

fn color_to_num(c: char) -> i32 {
  return match c {
    'r' => 0,
    'o' => 1,
    'y' => 2,
    'g' => 3,
    'b' => 4,
    'v' => 5,
    _ => {
      panic!("unexpected instr character {c}");
    }
  };
}

fn num_to_color(n: i32) -> char {
  return match n {
    0 => 'r',
    1 => 'o',
    2 => 'y',
    3 => 'g',
    4 => 'b',
    5 => 'v',
    _ => {
      panic!("unexpected instr num {n}");
    }
  };
}

fn pick_optimal_instr(start: i32, instrs: &HashMap<char, i32>) -> char {
  let mut curr = start;

  loop {
    let color = num_to_color(curr);
    if instrs.contains_key(&color) {
      return color
    }

    curr = (curr - 1).rem_euclid(6);
  }
}
