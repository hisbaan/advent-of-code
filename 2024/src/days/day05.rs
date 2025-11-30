use crate::Problem;

pub struct Day05 {}

impl Problem for Day05 {
  fn part1(&self, input: &[String]) -> String {
    let mut rules: Vec<(usize, usize)> = Vec::new();
    let mut ordering: Vec<Vec<usize>> = Vec::new();

    let mut parsing_rules = true;
    for line in input {
      if line == "" {
        parsing_rules = false;
        continue;
      }

      if parsing_rules {
        let split: Vec<&str> = line.split('|').collect();
        rules.push((
          split[0].parse::<usize>().unwrap(),
          split[1].parse::<usize>().unwrap(),
        ))
      } else {
        let split: Vec<usize> = line
          .split(',')
          .map(|n| n.parse::<usize>().unwrap())
          .collect();
        ordering.push(split)
      }
    }

    // if a page shows up on the left side of a rule for any page before it, ordering is
    // wrong
    let mut total = 0;
    for pages in ordering {
      if list_checker(&pages, &rules) {
        total += &pages[pages.len() / 2];
      }
    }

    return total.to_string();
  }

  fn part2(&self, input: &[String]) -> String {
    let mut rules: Vec<(usize, usize)> = Vec::new();
    let mut ordering: Vec<Vec<usize>> = Vec::new();

    let mut parsing_rules = true;
    for line in input {
      if line == "" {
        parsing_rules = false;
        continue;
      }

      if parsing_rules {
        let split: Vec<&str> = line.split('|').collect();
        rules.push((
          split[0].parse::<usize>().unwrap(),
          split[1].parse::<usize>().unwrap(),
        ))
      } else {
        let split: Vec<usize> = line
          .split(',')
          .map(|n| n.parse::<usize>().unwrap())
          .collect();
        ordering.push(split)
      }
    }

    // if a page shows up on the left side of a rule for any page before it, ordering is
    // wrong
    let mut total = 0;
    for pages in ordering {
      if !list_checker(&pages, &rules) {
        total += sort_and_return_middle(&pages, &rules);
      }
    }

    return total.to_string();
  }
}

fn list_checker(pages: &Vec<usize>, rules: &Vec<(usize, usize)>) -> bool {
  for i in 1..pages.len() {
    let pages_before = &pages[0..=i];
    let current_page = pages[i];
    for &prev_page in pages_before {
      if rules
        .iter()
        .filter(|rule| rule.1 == prev_page && rule.0 == current_page)
        .count()
        > 0
      {
        return false;
      }
    }
  }
  return true;
}

fn sort_and_return_middle(old: &Vec<usize>, rules: &Vec<(usize, usize)>) -> usize {
  let mut pages = old.to_vec();
  while !list_checker(&pages, rules) {
    for i in 0..pages.len() - 1 {
      // if oppsite rule exists, then swap them, else leave them
      if rules
        .iter()
        .filter(|rule| rule.1 == pages[i] && rule.0 == pages[i + 1])
        .count()
        > 0
      {
        let temp = pages[i];
        pages[i] = pages[i + 1];
        pages[i + 1] = temp;
      }
    }
  }
  return pages[pages.len() / 2];
}
