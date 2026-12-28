use std::{
    cmp::Reverse,
    collections::{HashMap, HashSet, VecDeque},
    io,
};

fn parse_input() -> HashMap<u32, HashSet<u32>> {
    let mut grid = HashMap::<u32, HashSet<u32>>::new();

    for line in io::stdin().lines() {
        let line = line.unwrap();
        let dash_idx = line.find('-').unwrap();
        let id = {
            let id_str = &line[..dash_idx];
            id_str.parse::<u32>().unwrap()
        };
        let connections = line[(dash_idx + 1)..]
            .split(',')
            .map(|x| x.parse().unwrap());

        for connection in connections {
            grid.entry(id).or_default().insert(connection);
            grid.entry(connection).or_default().insert(id);
        }
    }

    grid
}

fn compute_eccentricity(grid: &HashMap<u32, HashSet<u32>>, origin: u32) -> u32 {
    let mut queue = VecDeque::from(vec![(origin, 0)]);
    let mut distance = HashMap::<u32, u32>::new();

    while let Some((vertex, curr_distance)) = queue.pop_front() {
        if distance.contains_key(&vertex) {
            continue;
        }

        distance.insert(vertex, curr_distance);
        queue.extend(grid[&vertex].iter().map(|x| (*x, curr_distance + 1)));
    }

    let mut distance = distance.into_iter().collect::<Vec<(u32, u32)>>();
    distance.sort_unstable_by_key(|(_, a)| Reverse(*a));

    distance.first().unwrap().1
}

fn main() {
    let grid = parse_input();

    let mut eccentricities = grid
        .keys()
        .map(|key| {
            let eccentricity = compute_eccentricity(&grid, *key);
            (*key, eccentricity)
        })
        .collect::<Vec<(u32, u32)>>();

    eccentricities.sort_unstable_by_key(|(_, a)| *a);

    println!("central vertex is: {}", eccentricities.first().unwrap().0);
}
