use crate::Problem;
use regex::Regex;
use regex_split::RegexSplit;

pub struct Day03 {}

impl Problem for Day03 {
  fn part1(&self, input: &[String]) -> String {
    let re = Regex::new(r"mul\((\d+),(\d+)\)").unwrap();
    let mut total = 0;
    for (_, [num1, num2]) in re
      .captures_iter(&input.join("\n"))
      .map(|caps| caps.extract())
    {
      total += num1.parse::<usize>().unwrap() * num2.parse::<usize>().unwrap();
    }

    return total.to_string();
  }

  fn part2(&self, input: &[String]) -> String {
    let re = Regex::new(r"mul\((\d+),(\d+)\)").unwrap();

    let mut prefixed_input: String = "do()".to_owned();
    prefixed_input.push_str(&input.join("\n"));

    let split_re = regex::Regex::new(r"do\(\)|don't\(\)").unwrap();
    let mut total = 0;
    for split_input in split_re.split_inclusive_left(&prefixed_input) {
      if !split_input.starts_with("do()") {
        continue;
      }
      for (_, [num1, num2]) in re.captures_iter(&split_input).map(|caps| caps.extract()) {
        total += num1.parse::<usize>().unwrap() * num2.parse::<usize>().unwrap();
      }
    }

    return total.to_string();
  }
}
