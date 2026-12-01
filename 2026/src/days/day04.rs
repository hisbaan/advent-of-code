use crate::Problem;

pub struct Day04 {}

impl Problem for Day04 {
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
  assert_eq!((Day04 {}).part1(input), "");
}

#[test]
fn part_2_example() {
  let input = &[
    ""
  ]
  .map(String::from);
  assert_eq!((Day04 {}).part2(input), "");
}


