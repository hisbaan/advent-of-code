use crate::Problem;

pub struct Day02 {}

impl Problem for Day02 {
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
  assert_eq!((Day02 {}).part1(input), "");
}

#[test]
fn part_2_example() {
  let input = &[
    ""
  ]
  .map(String::from);
  assert_eq!((Day02 {}).part2(input), "");
}


