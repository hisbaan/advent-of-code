use std::collections::HashSet;

use crate::Problem;

pub struct Day12 {}

impl Problem for Day12 {
  fn part1(&self, input: &[String]) -> String {
    let garden: Vec<Vec<char>> = input.iter().map(|i| i.chars().collect()).collect();

    let mut regions: Vec<Vec<Point>> = Vec::new();
    let mut seen: HashSet<Point> = HashSet::new();

    for y in 0..garden.len() {
      for x in 0..garden[y].len() {
        if seen.get(&(x, y)).is_some() {
          continue;
        }
        regions.push(build_region(&garden, (x, y), &mut seen));
      }
    }

    let mut total = 0;
    for region in regions {
      total += region.len() * perimeter(&region);
    }

    return total.to_string();
  }

  fn part2(&self, input: &[String]) -> String {
    let garden: Vec<Vec<char>> = input.iter().map(|i| i.chars().collect()).collect();

    let mut regions: Vec<Vec<Point>> = Vec::new();
    let mut seen: HashSet<Point> = HashSet::new();

    for y in 0..garden.len() {
      for x in 0..garden[y].len() {
        if seen.get(&(x, y)).is_some() {
          continue;
        }
        regions.push(build_region(&garden, (x, y), &mut seen));
      }
    }

    let mut total = 0;
    for region in regions {
      total += region.len() * num_sides(&region, &garden);
    }

    return total.to_string();
  }
}

fn build_region(garden: &Vec<Vec<char>>, pos: Point, seen: &mut HashSet<Point>) -> Vec<Point> {
  let directions = [(1, 0), (-1, 0), (0, 1), (0, -1)];

  // consider hashset
  seen.insert(pos);
  let mut region: Vec<Point> = Vec::from([pos]);
  for dir in directions {
    let nx = dir.0 + pos.0 as isize;
    let ny = dir.1 + pos.1 as isize;

    if nx < 0 || nx as usize >= garden[0].len() || ny < 0 || ny as usize >= garden.len() {
      continue;
    }
    let nxu = nx as usize;
    let nyu = ny as usize;

    if seen.get(&(nxu, nyu)).is_some() {
      continue;
    }
    if garden[nyu][nxu] != garden[pos.1][pos.0] {
      continue;
    }
    region.append(&mut build_region(garden, (nxu, nyu), seen))
  }
  return region;
}

fn perimeter(region: &Vec<Point>) -> usize {
  let mut total = 0;
  for (x, y) in region {
    total += 4
      - region
        .iter()
        .filter(|next| {
          next.0 == *x && next.1.abs_diff(*y) == 1 || next.1 == *y && next.0.abs_diff(*x) == 1
        })
        .count();
  }
  return total;
}

type Point = (usize, usize);
type Edge = ((isize, isize), (isize, isize));

fn num_sides(region: &Vec<Point>, garden: &Vec<Vec<char>>) -> usize {
  let directions: [(isize, isize); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];

  let mut edges: HashSet<Edge> = HashSet::new();
  for &(x, y) in region {
    for (dx, dy) in directions {
      let nx = x as isize + dx;
      let ny = y as isize + dy;

      if ny >= 0
        && nx >= 0
        && (ny as usize) < garden.len()
        && (nx as usize) < garden[y].len()
        && garden[y][x] == garden[ny as usize][nx as usize]
      {
        continue;
      }
      edges.insert(((x as isize, y as isize), (nx, ny)));
    }
  }

  let mut edges_vec = Vec::from_iter(edges.iter().cloned());
  edges_vec.sort();

  for edge in edges_vec {
    if edge.0 .0 == edge.1 .0 {
      // horizontal
      if edges.contains(&((edge.0 .0 + 1, edge.0 .1), (edge.1 .0 + 1, edge.1 .1))) {
        edges.remove(&edge);
      }
    } else {
      // vertical
      if edges.contains(&((edge.0 .0, edge.0 .1 + 1), (edge.1 .0, edge.1 .1 + 1))) {
        edges.remove(&edge);
      }
    }
  }

  return edges.len();
}
