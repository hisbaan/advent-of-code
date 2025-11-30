use crate::Problem;

pub struct Day01 {}

impl Problem for Day01 {
  fn part1(&self, input: &[String]) -> String {
    let mut list1: Vec<usize> = Vec::new();
    let mut list2: Vec<usize> = Vec::new();

    for line in input {
      let temp = line.split_whitespace().collect::<Vec<_>>();
      list1.push(temp[0].parse::<usize>().unwrap());
      list2.push(temp[1].parse::<usize>().unwrap());
    }

    list1.sort();
    list2.sort();

    let mut total = 0;
    for i in 0..list1.len() {
      total += list1[i].abs_diff(list2[i])
    }

    return total.to_string();
  }

  fn part2(&self, input: &[String]) -> String {
    let mut list1: Vec<usize> = Vec::new();
    let mut list2: Vec<usize> = Vec::new();

    for line in input {
      let temp = line.split("   ").collect::<Vec<_>>();
      list1.push(temp[0].parse::<usize>().unwrap());
      list2.push(temp[1].parse::<usize>().unwrap());
    }

    let mut total = 0;
    for i in 0..list1.len() {
      total += list1[i] * list2.iter().filter(|&n| *n == list1[i]).count()
    }

    return total.to_string();
  }
}
