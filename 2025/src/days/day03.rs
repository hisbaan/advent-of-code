use crate::Problem;

pub struct Day03 {}

impl Problem for Day03 {
  fn part1(&self, input: &[String]) -> String {
    let mut jolt = 0;

    for line in input {
      let nums: Vec<u32> = line.chars().map(|c| c.to_digit(10).unwrap()).collect();

      // determine largest number that is not the last
      let mut max_index = 0;
      for i in 1..nums.len() - 1 {
        if nums[i] > nums[max_index] {
          max_index = i;
        }
      }

      // dtermine largest number after the max index
      let mut after_max_index = max_index + 1;
      for i in after_max_index + 1..nums.len() {
        if nums[i] > nums[after_max_index] {
          after_max_index = i;
        }
      }

      jolt += (nums[max_index].to_string() + &nums[after_max_index].to_string())
        .parse::<usize>()
        .unwrap();
    }

    return jolt.to_string();
  }

  fn part2(&self, input: &[String]) -> String {
    let mut jolt = 0;

    for line in input {
      let nums: Vec<u32> = line.chars().map(|c| c.to_digit(10).unwrap()).collect();

      let mut sum = String::from("");
      let mut after = 0;
      let mut before = nums.len() - 12;
      for _ in 0..12 {
        let index = find_next_largest_after(nums.clone(), after, before);
        after = index + 1;
        before += 1;
        sum += &nums[index].to_string();
      }

      jolt += sum.parse::<usize>().unwrap();
    }

    return jolt.to_string();
  }
}

fn find_next_largest_after(nums: Vec<u32>, after_index: usize, before_index: usize) -> usize {
  assert!(after_index < nums.len());
  assert!(before_index < nums.len());

  let mut max_index = after_index;
  for i in after_index..before_index+1 {
    if nums[i] > nums[max_index] {
      max_index = i;
    }
  }

  max_index
}

#[test]
fn part_1_example() {
  let input = &[
    "987654321111111",
    "811111111111119",
    "234234234234278",
    "818181911112111",
  ]
  .map(String::from);
  assert_eq!((Day03 {}).part1(input), "357");
}

#[test]
fn part_2_example() {
  let input = &[
    "987654321111111",
    "811111111111119",
    "234234234234278",
    "818181911112111",
  ]
  .map(String::from);
  assert_eq!((Day03 {}).part2(input), "3121910778619");
}
