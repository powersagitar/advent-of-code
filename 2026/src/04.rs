use std::collections::HashMap;
use std::io;

fn get_num_of_instructions(input: String) -> usize {
    'inst_len: for inst_len in 1..=input.len() {
        let mut groups: HashMap<usize, char> = HashMap::new();

        for (idx, c) in input.chars().enumerate() {
            if c == '?' {
                continue;
            }

            let group = idx % inst_len;

            if let Some(&existing_c) = groups.get(&group) {
                if existing_c != c {
                    continue 'inst_len;
                }
            } else {
                groups.insert(group, c);
            }
        }

        return inst_len;
    }

    1
}

fn main() {
    let input: Vec<String> = io::stdin().lines().map(|line| line.unwrap()).collect();
    let input = input.join("");

    let instructions = get_num_of_instructions(input);

    println!("total # of instructions: {instructions}");
}
