use core::panic;
use nalgebra::DMatrix;
use regex::Regex;
use std::collections::{HashMap, HashSet, VecDeque};

use crate::Problem;

pub struct Day07 {}

impl Problem for Day07 {
  fn part1(&self, input: &[String]) -> String {
    let re_is_at = Regex::new(r"([A-Z]+) is at (\d+),(\d+)").unwrap();
    let re_is_from = Regex::new(r"([A-Z]+) is ([+-]\d+),([+-]\d+) from ([A-Z]+)").unwrap();
    let re_is_between = Regex::new(r"([A-Z]+) is between ([A-Z]+) and ([A-Z]+)").unwrap();

    let mut node_clues = HashMap::<String, Vec<String>>::new();

    for line in input {
      let node = line.split(' ').next().unwrap().to_string();
      let val = node_clues.entry(node).or_insert(Vec::<String>::new());
      val.push(line.clone());
    }

    let mut queue = VecDeque::new();
    queue.push_front("SHOVEL".to_string());

    let mut node_pos = HashMap::<String, (usize, usize)>::new();

    // val nodes depend on key
    let mut node_deps = HashMap::<String, Vec<String>>::new();
    let mut seen_forward = HashSet::<String>::new();

    while let Some(curr) = queue.pop_front() {
      let clues = node_clues.get(&curr).expect("broken chain found");
      if seen_forward.contains(&curr) {
        break;
      }
      seen_forward.insert(curr.clone());

      for clue in clues {
        match clue {
          s if re_is_at.is_match(s) => {
            let caps = re_is_at.captures(s).unwrap();
            node_pos.insert(
              curr.clone(),
              (
                caps[2].parse::<usize>().unwrap(),
                caps[3].parse::<usize>().unwrap(),
              ),
            );
          }
          s if re_is_from.is_match(s) => {
            let caps = re_is_from.captures(s).unwrap();

            queue.push_back(caps[4].to_string());

            node_deps
              .entry(caps[4].to_string())
              .or_default()
              .push(curr.clone());
          }
          s if re_is_between.is_match(s) => {
            let caps = re_is_between.captures(s).unwrap();

            let rel_node_1 = node_pos.get(&caps[2]);
            let rel_node_2 = node_pos.get(&caps[3]);

            if rel_node_1.is_none() {
              queue.push_back(caps[2].to_string());
              node_deps
                .entry(caps[2].to_string())
                .or_default()
                .push(curr.clone());
            }
            if rel_node_2.is_none() {
              queue.push_back(caps[3].to_string());
              node_deps
                .entry(caps[3].to_string())
                .or_default()
                .push(curr.clone());
            }
          }
          _ => {
            panic!("Invalid line: {clue}");
          }
        }
      }
    }

    queue.clear();
    for node in node_pos.keys() {
      if let Some(deps) = node_deps.get(node) {
        queue.extend(deps.iter().map(|s| s.clone()));
      }
    }

    while let Some(curr) = queue.pop_front() {
      if node_pos.contains_key(&curr) {
        continue;
      }

      let clues = node_clues.get(&curr).expect("broken chain found");
      for clue in clues {
        match clue {
          s if re_is_from.is_match(s) => {
            let caps = re_is_from.captures(s).unwrap();

            if let Some(rel_node_pos) = node_pos.get(&caps[4]) {
              let x = caps[2].parse::<isize>().unwrap();
              let y = caps[3].parse::<isize>().unwrap();

              node_pos.insert(
                curr.clone(),
                (
                  ((rel_node_pos.0 as isize) + x) as usize,
                  ((rel_node_pos.1 as isize) + y) as usize,
                ),
              );

              if let Some(deps) = node_deps.get(&curr) {
                queue.extend(deps.iter().map(|s| s.clone()));
              }
              break;
            }

            node_deps
              .entry(caps[4].to_string())
              .or_default()
              .push(curr.clone());
          }
          s if re_is_between.is_match(s) => {
            let caps = re_is_between.captures(s).unwrap();

            let rel_node_1 = node_pos.get(&caps[2]);
            let rel_node_2 = node_pos.get(&caps[3]);

            if rel_node_1.is_some() && rel_node_2.is_some() {
              let rel_node_1_pos = rel_node_1.unwrap();
              let rel_node_2_pos = rel_node_2.unwrap();

              let x = (rel_node_1_pos.0 + rel_node_2_pos.0) / 2;
              let y = (rel_node_1_pos.1 + rel_node_2_pos.1) / 2;

              node_pos.insert(curr.clone(), (x, y));

              if let Some(deps) = node_deps.get(&curr) {
                queue.extend(deps.iter().map(|s| s.clone()));
              }
              break;
            }
          }
          _ => {
            panic!("Invalid line: {clue}");
          }
        }
      }
    }

    let shovel_pos = node_pos
      .get(&"SHOVEL".to_string())
      .copied()
      .expect("shovel not found");

    return format!("{},{}", shovel_pos.0, shovel_pos.1);
  }

  fn part2(&self, input: &[String]) -> String {
    return solve_system(input, "X");
  }
}

fn solve_system(input: &[String], target: &str) -> String {
  let re_is_at = Regex::new(r"([A-Z]+) is at (\d+),(\d+)").unwrap();
  let re_is_from = Regex::new(r"([A-Z]+) is ([+-]\d+),([+-]\d+) from ([A-Z]+)").unwrap();
  let re_is_between = Regex::new(r"([A-Z]+) is between ([A-Z]+) and ([A-Z]+)").unwrap();

  // map nodes to indexes
  let mut ids = HashMap::<String, usize>::new();
  let mut get_id = |name: &str| {
    let next = ids.len();
    *ids.entry(name.to_string()).or_insert(next)
  };

  // build linear system of equations
  let mut eqs = Vec::new();
  for line in input {
    if let Some(c) = re_is_at.captures(line) {
      let a = get_id(&c[1]);
      eqs.push((
        vec![(a, 1.0)],
        c[2].parse::<f64>().unwrap(),
        c[3].parse::<f64>().unwrap(),
      ));
    } else if let Some(c) = re_is_from.captures(line) {
      let (a, b) = (get_id(&c[1]), get_id(&c[4]));
      eqs.push((
        vec![(a, 1.0), (b, -1.0)],
        c[2].parse().unwrap(),
        c[3].parse().unwrap(),
      ));
    } else if let Some(c) = re_is_between.captures(line) {
      let (z, a, b) = (get_id(&c[1]), get_id(&c[2]), get_id(&c[3]));
      eqs.push((vec![(z, 2.0), (a, -1.0), (b, -1.0)], 0.0, 0.0));
    }
  }

  // build matrices from equations
  let rows = eqs.len();
  let cols = ids.len();
  let mut a = DMatrix::<f64>::zeros(rows, cols);
  let mut b = DMatrix::<f64>::zeros(rows, 2);

  for (r, (terms, rx, ry)) in eqs.into_iter().enumerate() {
    for (c, coeff) in terms {
      a[(r, c)] += coeff;
    }
    b[(r, 0)] = rx;
    b[(r, 1)] = ry;
  }

  // solve LSE using nalgebra
  let solution = a
    .svd(true, true)
    .solve(&b, 1e-9)
    .expect("No solution found");

  let target_col = ids[target];
  let x = solution[(target_col, 0)].round() as isize;
  let y = solution[(target_col, 1)].round() as isize;
  format!("{x},{y}")
}

#[test]
fn part_1_example() {
  let input = &[
    "A is at 10606,13707",
    "B is +17,-161 from A",
    "C is -91,+60 from D",
    "E is at 10379,13888",
    "G is +0,-0 from H",
    "SHOVEL is between F and C",
    "F is at 9960,13817",
    "D is between E and B",
  ]
  .map(String::from);
  assert_eq!((Day07 {}).part1(input), "10185,13797");
}
