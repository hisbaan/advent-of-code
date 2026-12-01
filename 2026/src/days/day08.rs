use crate::Problem;

pub struct Day08 {}

impl Problem for Day08 {
  fn part1(&self, input: &[String]) -> String {
    return input[0].to_string();
  }

  fn part2(&self, input: &[String]) -> String {
    return input[0].to_string();
  }
}

#[test]
fn part_1_example() {
  let input = &[
    ""
  ]
  .map(String::from);
  assert_eq!((Day08 {}).part1(input), "");
}

#[test]
fn part_2_example() {
  let input = &[
    ""
  ]
  .map(String::from);
  assert_eq!((Day08 {}).part2(input), "");
}


