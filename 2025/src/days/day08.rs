use std::collections::{HashMap, HashSet};

use itertools::Itertools;

use crate::Problem;

pub struct Day08 {}

impl Problem for Day08 {
  fn part1(&self, input: &[String]) -> String {
    let coords = input
      .into_iter()
      .map(|s| {
        let split = s
          .split(',')
          .map(|n| n.parse::<usize>().unwrap())
          .collect::<Vec<usize>>();
        Coord {
          x: split[0],
          y: split[1],
          z: split[2],
        }
      })
      .collect::<Vec<Coord>>();

    let mut distance_to_origin: HashMap<Coord, f64> = HashMap::new();
    for coord in coords.clone() {
      let distance = ((coord.x.pow(2) + coord.y.pow(2) + coord.z.pow(2)) as f64).sqrt();
      distance_to_origin.insert(coord, distance);
    }

    let mut distances: Vec<(Coord, Coord, f64)> = vec![];
    for from_coord in coords.clone() {
      for to_coord in coords.clone() {
        if from_coord == to_coord
          || distance_to_origin.get(&from_coord).unwrap()
            > distance_to_origin.get(&to_coord).unwrap()
        {
          continue;
        }

        let distance = ((from_coord.x.abs_diff(to_coord.x).pow(2)
          + from_coord.y.abs_diff(to_coord.y).pow(2)
          + from_coord.z.abs_diff(to_coord.z).pow(2)) as f64)
          .sqrt();
        distances.push((from_coord, to_coord, distance));
      }
    }
    distances.sort_by(|a, b| b.2.partial_cmp(&a.2).unwrap());

    let mut circuits: Vec<HashSet<Coord>> = vec![];

    let mut i = 0;
    while i < 10 { // NOTE set to 1000 for real input
      if let Some((from_coord, to_coord, _distance)) = distances.pop() {
        let from = circuits.iter().position(|c| c.contains(&from_coord));
        let to = circuits.iter().position(|c| c.contains(&to_coord));

        match (from, to) {
          (None, None) => {
            circuits.push(HashSet::from([from_coord, to_coord]));
          }
          (Some(from), None) => {
            circuits[from].insert(to_coord);
          }
          (None, Some(to)) => {
            circuits[to].insert(from_coord);
          }
          (Some(from), Some(to)) => {
            if from != to {
              let to_circuits = circuits[to].clone();
              circuits[from].extend(to_circuits);
              circuits.remove(to);
            }
          }
        }
      }

      i += 1;
    }

    let lengths: Vec<usize> = circuits
      .iter()
      .map(|c| c.len())
      .sorted_by(|a, b| b.cmp(a))
      .collect();

    return (lengths[0] * lengths[1] * lengths[2]).to_string();
  }

  fn part2(&self, input: &[String]) -> String {
    let coords = input
      .into_iter()
      .map(|s| {
        let split = s
          .split(',')
          .map(|n| n.parse::<usize>().unwrap())
          .collect::<Vec<usize>>();
        Coord {
          x: split[0],
          y: split[1],
          z: split[2],
        }
      })
      .collect::<Vec<Coord>>();

    let mut distance_to_origin: HashMap<Coord, f64> = HashMap::new();
    for coord in coords.clone() {
      let distance = ((coord.x.pow(2) + coord.y.pow(2) + coord.z.pow(2)) as f64).sqrt();
      distance_to_origin.insert(coord, distance);
    }

    let mut distances: Vec<(Coord, Coord, f64)> = vec![];
    for from_coord in coords.clone() {
      for to_coord in coords.clone() {
        if from_coord == to_coord
          || distance_to_origin.get(&from_coord).unwrap()
            > distance_to_origin.get(&to_coord).unwrap()
        {
          continue;
        }

        let distance = ((from_coord.x.abs_diff(to_coord.x).pow(2)
          + from_coord.y.abs_diff(to_coord.y).pow(2)
          + from_coord.z.abs_diff(to_coord.z).pow(2)) as f64)
          .sqrt();
        distances.push((from_coord, to_coord, distance));
      }
    }
    distances.sort_by(|a, b| b.2.partial_cmp(&a.2).unwrap());

    let mut circuits: Vec<HashSet<Coord>> = vec![];

    return loop {
      if let Some((from_coord, to_coord, _distance)) = distances.pop() {
        let from = circuits.iter().position(|c| c.contains(&from_coord));
        let to = circuits.iter().position(|c| c.contains(&to_coord));

        match (from, to) {
          (None, None) => {
            circuits.push(HashSet::from([from_coord, to_coord]));
          }
          (Some(from), None) => {
            circuits[from].insert(to_coord);
          }
          (None, Some(to)) => {
            circuits[to].insert(from_coord);
          }
          (Some(from), Some(to)) => {
            if from != to {
              let to_circuits = circuits[to].clone();
              circuits[from].extend(to_circuits);
              circuits.remove(to);
            }
          }
        }

        if circuits.len() == 1 && circuits[0].len() == input.len() {
          break from_coord.x * to_coord.x;
        }
      }
    }.to_string();
  }
}

#[derive(Debug, Hash, Eq, PartialEq, Clone, Copy)]
struct Coord {
  x: usize,
  y: usize,
  z: usize,
}

#[test]
fn part_1_example() {
  let input = &[
    "162,817,812",
    "57,618,57",
    "906,360,560",
    "592,479,940",
    "352,342,300",
    "466,668,158",
    "542,29,236",
    "431,825,988",
    "739,650,466",
    "52,470,668",
    "216,146,977",
    "819,987,18",
    "117,168,530",
    "805,96,715",
    "346,949,466",
    "970,615,88",
    "941,993,340",
    "862,61,35",
    "984,92,344",
    "425,690,689",
  ]
  .map(String::from);
  assert_eq!((Day08 {}).part1(input), "40");
}

#[test]
fn part_2_example() {
  let input = &[
    "162,817,812",
    "57,618,57",
    "906,360,560",
    "592,479,940",
    "352,342,300",
    "466,668,158",
    "542,29,236",
    "431,825,988",
    "739,650,466",
    "52,470,668",
    "216,146,977",
    "819,987,18",
    "117,168,530",
    "805,96,715",
    "346,949,466",
    "970,615,88",
    "941,993,340",
    "862,61,35",
    "984,92,344",
    "425,690,689",
  ]
  .map(String::from);
  assert_eq!((Day08 {}).part2(input), "25272");
}
