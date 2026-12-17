use std::collections::HashMap;
use std::io;

const WAYPOINTS: &str = "roygbv";

fn waypoint_to_distance(current: char, target: char) -> usize {
    if current == target {
        WAYPOINTS.len()
    } else {
        let current_pos = WAYPOINTS.find(current).unwrap() as i32;
        let target_pos = WAYPOINTS.find(target).unwrap() as i32;
        (target_pos - current_pos + WAYPOINTS.len() as i32) as usize % WAYPOINTS.len()
    }
}

fn preprocess(input: String) -> String {
    let mut freq_map: HashMap<char, usize> = HashMap::new();
    for c in input.chars() {
        freq_map.entry(c).and_modify(|c| *c += 1).or_insert(1);
    }

    let mut processed: String = "".to_owned();
    let r_str = "r".repeat(freq_map.get(&'r').unwrap_or(&0).to_owned());
    processed += &r_str;

    for waypoint in WAYPOINTS[1..].chars().rev() {
        let waypoint_str =
            String::from(waypoint).repeat(freq_map.get(&waypoint).unwrap_or(&0).to_owned());
        processed += &waypoint_str;
    }

    processed
}

fn main() {
    let input = {
        let raw = io::read_to_string(io::stdin()).unwrap();
        "r".to_owned() + &raw
    };

    let preprocessed = preprocess(input);

    let mut distance_traveled = 0;

    for (current, target) in preprocessed.chars().zip(preprocessed.chars().skip(1)) {
        distance_traveled += waypoint_to_distance(current, target);
    }

    println!("distance traveled: {distance_traveled}");
}
