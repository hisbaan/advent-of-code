use std::collections::HashMap;

use crate::Problem;

pub struct Day01 {}

impl Problem for Day01 {
  fn part1(&self, input: &[String]) -> String {
    let mut map = HashMap::<String, usize>::new();

    for num in input {
      *map.entry(num.to_string()).or_insert(0) += 1;
    }

    let sorted = {
      let mut v: Vec<(&String, &usize)> = map.iter().collect();
      v.sort_by(|a, b| b.1.cmp(a.1));
      v
    };

    return (sorted[0].0.parse::<usize>().unwrap() * sorted[1].0.parse::<usize>().unwrap() * sorted[2].0.parse::<usize>().unwrap()).to_string()
  }

  fn part2(&self, input: &[String]) -> String {
    let mut map = HashMap::<String, usize>::new();

    for num in input {
      *map.entry(num.to_string()).or_insert(0) += 1;
    }

    let sorted = {
      let mut v: Vec<(&String, &usize)> = map.iter().collect();
      v.sort_by(|a, b| a.1.cmp(b.1));
      v
    };

    return (sorted[0].0.parse::<usize>().unwrap() * sorted[1].0.parse::<usize>().unwrap() * sorted[2].0.parse::<usize>().unwrap()).to_string()
  }
}

#[test]
fn part_1_example() {
  let input = &[
    ""
  ]
  .map(String::from);
  assert_eq!((Day01 {}).part1(input), "");
}

#[test]
fn part_2_example() {
  let input = &[
    ""
  ]
  .map(String::from);
  assert_eq!((Day01 {}).part2(input), "");
}

