use std::collections::{HashMap, HashSet, VecDeque};

use crate::Problem;

pub struct Day06 {}

impl Problem for Day06 {
  fn part1(&self, input: &[String]) -> String {
    let mut nodes = HashMap::<String, HashSet<String>>::new();

    for line in input {
      let split = line
        .split(['-', ','])
        .map(|s| s.to_string())
        .collect::<Vec<String>>();

      for id in split {
        nodes.insert(id, HashSet::<String>::new());
      }
    }

    for line in input {
      let split = line
        .split(['-', ','])
        .map(|s| s.to_string())
        .collect::<Vec<String>>();

      for id in split[1..].iter() {
        nodes.get_mut(&split[0]).unwrap().insert(id.to_string());
        nodes.get_mut(id).unwrap().insert(split[0].to_string());
      }
    }

    let corners = nodes
      .iter()
      .filter(|kv| kv.1.len() == 2)
      .map(|kv| kv.0.to_string())
      .collect::<Vec<String>>();

    let corner_1_dist = search(corners[0].clone(), &nodes);
    let corner_2_dist = search(corners[1].clone(), &nodes);
    let corner_3_dist = search(corners[2].clone(), &nodes);
    let corner_4_dist = search(corners[3].clone(), &nodes);

    let k = nodes.keys().len().isqrt();

    let center_node = nodes
      .keys()
      .find(|node| {
        corner_1_dist[*node] == k - 1
          && corner_2_dist[*node] == k - 1
          && corner_3_dist[*node] == k - 1
          && corner_4_dist[*node] == k - 1
      })
      .unwrap();

    return center_node.to_string();
  }

  fn part2(&self, input: &[String]) -> String {
    let mut nodes = HashMap::<String, HashSet<String>>::new();

    for line in input {
      let split = line
        .split(['-', ','])
        .map(|s| s.to_string())
        .collect::<Vec<String>>();

      for id in split {
        nodes.insert(id, HashSet::<String>::new());
      }
    }

    for line in input {
      let split = line
        .split(['-', ','])
        .map(|s| s.to_string())
        .collect::<Vec<String>>();

      for id in split[1..].iter() {
        nodes.get_mut(&split[0]).unwrap().insert(id.to_string());
        nodes.get_mut(id).unwrap().insert(split[0].to_string());
      }
    }

    let k = nodes.keys().len().isqrt();

    let corners = nodes
      .iter()
      .filter(|kv| kv.1.len() == 2)
      .map(|kv| kv.0.to_string())
      .collect::<Vec<String>>();

    let mut grid = vec![vec!["".to_string(); k]; k];
    let mut pos_map = HashMap::<String, (usize, usize)>::new();

    grid[0][0] = corners[0].clone();
    pos_map.insert(corners[0].clone(), (0, 0));

    // top edge
    let mut curr = corners[0].clone();
    let mut i = 1;
    loop {
      for edge in &nodes[&curr] {
        if nodes[edge].len() == 4 || pos_map.contains_key(edge) {
          continue;
        }
        grid[0][i] = edge.clone();
        pos_map.insert(edge.clone(), (i, 0));
        curr = edge.clone();
        i += 1;
        break;
      }

      if nodes[&curr].len() == 2 {
        break;
      }
    }

    // left edge
    curr = corners[0].clone();
    let mut i = 1;
    loop {
      for edge in &nodes[&curr] {
        if nodes[edge].len() == 4 || pos_map.contains_key(edge) {
          continue;
        }
        grid[i][0] = edge.clone();
        pos_map.insert(edge.clone(), (0, i));
        curr = edge.clone();
        i += 1;
        break;
      }

      if nodes[&curr].len() == 2 {
        break;
      }
    }

    // remaining nodes
    for y in 1..k {
      for x in 1..k {
        let top = grid[y - 1][x].clone();
        let left = grid[y][x - 1].clone();

        let node = nodes[&top]
          .iter()
          .filter(|&node| !pos_map.contains_key(node))
          .filter(|&top_edge| nodes[&left].iter().any(|left_edge| top_edge == left_edge))
          .next()
          .unwrap();

        grid[y][x] = node.clone();
        pos_map.insert(node.clone(), (x, y));
      }
    }

    let pins = [("1", (47, 30)), ("2", (29, 59)), ("3", (56, 35))];

    // determine valid shift + rotation + mirror transformation
    let (valid_sym, dx, dy) = (0..8)
      .find_map(|sym| {
        let (r1x, r1y) = transform(pos_map[pins[0].0], k, sym);
        let dx = pins[0].1.0 - r1x;
        let dy = pins[0].1.1 - r1y;

        let all_match = pins.iter().all(|(id, (tx, ty))| {
          let (rx, ry) = transform(pos_map[*id], k, sym);
          rx + dx == *tx && ry + dy == *ty
        });

        all_match.then_some((sym, dx, dy))
      })
      .expect("No symmetry + translation matched the 3 pins");

    // use valid transformation for final answer
    let (rx, ry) = transform(pos_map["2026"], k, valid_sym);
    return format!("{},{}", rx + dx, ry + dy);
  }
}

fn transform((x, y): (usize, usize), k: usize, sym: usize) -> (isize, isize) {
  // horizontal flip
  let (x, y) = if sym >= 4 { (k - 1 - x, y) } else { (x, y) };
  // rotations
  let (rx, ry) = match sym % 4 {
    0 => (x, y),
    1 => (k - 1 - y, x),
    2 => (k - 1 - x, k - 1 - y),
    3 => (y, k - 1 - x),
    _ => unreachable!(),
  };
  (rx as isize, ry as isize)
}

fn search(start: String, nodes: &HashMap<String, HashSet<String>>) -> HashMap<String, usize> {
  let mut queue = VecDeque::new();
  let mut distance = HashMap::<String, usize>::new();

  distance.insert(start.clone(), 0);
  queue.push_back(start);

  while let Some(curr) = queue.pop_front() {
    let curr_dist = distance[&curr];
    let edges = nodes.get(&curr).unwrap();
    for edge in edges {
      if !distance.contains_key(edge) {
        distance.insert(edge.clone(), curr_dist + 1);
        queue.push_back(edge.clone());
      }
    }
  }

  return distance;
}
