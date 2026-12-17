use std::cmp::Reverse;
use std::collections::HashMap;
use std::io;

fn main() {
    let ids: Vec<i32> = io::stdin()
        .lines()
        .map(|line| {
            let line = line.unwrap();
            line.parse().unwrap()
        })
        .collect();

    let id_freq: HashMap<i32, usize> = {
        let mut map = HashMap::new();

        for id in ids {
            map.entry(id).and_modify(|count| *count += 1).or_insert(1);
        }

        map
    };

    let top_3_ids: Vec<(&i32, &usize)> = {
        let mut ids: Vec<(&i32, &usize)> = id_freq.iter().collect();
        ids.sort_unstable_by_key(|&(_, freq)| Reverse(freq));
        ids.truncate(3);
        ids
    };

    let least_common_3_ids: Vec<(&i32, &usize)> = {
        let mut ids: Vec<(&i32, &usize)> = id_freq.iter().collect();
        ids.sort_unstable_by_key(|&(_, freq)| freq);
        ids.truncate(3);
        ids
    };

    let top_product: i32 = {
        let mut product = 1;
        for (id, _) in top_3_ids {
            product *= id;
        }
        product
    };

    let least_product: i32 = {
        let mut product = 1;
        for (id, _) in least_common_3_ids {
            product *= id;
        }
        product
    };

    println!("product of most common ids: {top_product}");
    println!("product of least common ids: {least_product}");
}
