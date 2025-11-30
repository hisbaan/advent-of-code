use std::collections::HashMap;

use crate::Problem;

pub struct Day19 {}

impl Problem for Day19 {
  fn part1(&self, input: &[String]) -> String {
    let mut towels: Vec<&str> = input[0].split(", ").collect::<Vec<&str>>();
    towels.sort_by(|one, two| two.len().cmp(&one.len()));

    let patterns = &input[2..]
      .iter()
      .map(|s| s.trim_end())
      .collect::<Vec<&str>>();

    let mut num_matches = 0;
    for pattern in patterns {
      if matching_substrings(&towels, pattern) {
        num_matches += 1;
      }
    }

    return num_matches.to_string();
  }

  fn part2(&self, input: &[String]) -> String {
    let mut towels: Vec<&str> = input[0].split(", ").collect::<Vec<&str>>();
    towels.sort_by(|one, two| two.len().cmp(&one.len()));

    let patterns = &input[2..]
      .iter()
      .map(|s| s.trim_end())
      .collect::<Vec<&str>>();

    let mut total = 0;
    for pattern in patterns {
      total += count_matching_substrings(&towels, pattern, &mut HashMap::new());
    }

    return total.to_string();
  }
}

fn matching_substrings(towels: &Vec<&str>, pattern: &str) -> bool {
  if pattern.is_empty() {
    return true;
  }
  for towel in towels.iter().filter(|t| t.len() <= pattern.len()) {
    if pattern.starts_with(towel) && matching_substrings(towels, &pattern[towel.len()..]) {
      return true;
    }
  }
  return false;
}

fn count_matching_substrings(
  towels: &Vec<&str>,
  pattern: &str,
  cache: &mut HashMap<String, usize>,
) -> usize {
  if pattern.is_empty() {
    return 1;
  }
  if let Some(&val) = cache.get(&pattern.to_string()) {
    return val;
  }
  let mut total = 0;
  for towel in towels.iter().filter(|t| t.len() <= pattern.len()) {
    if pattern.starts_with(towel) {
      let val = count_matching_substrings(towels, &pattern[towel.len()..], cache);
      cache.insert(pattern[towel.len()..].to_string(), val);
      total += val;
    }
  }
  return total;
}
