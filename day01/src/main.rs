use std::{
    fs::File,
    io::{BufRead, BufReader},
};

struct Count {
    id: u32,
    count: u32,
}

fn main() {
    let ids: Vec<u32> = real_ids();

    let mut counts: Vec<Count> = Vec::new();

    for id in ids {
        if let Some(found) = counts.iter_mut().find(|count| count.id == id) {
            found.count += 1;
        } else {
            counts.push(Count { id: id, count: 1 })
        }
    }

    counts.sort_by(|count_a, count_b| count_b.count.cmp(&count_a.count));
    let high_product = counts.iter().take(3).fold(1, |acc, id| acc * id.id);
    println!("product of 3 highest: {}", high_product);

    counts.sort_by(|count_a, count_b| count_a.count.cmp(&count_b.count));
    let low_product = counts.iter().take(3).fold(1, |acc, id| acc * id.id);
    println!("product of 3 lowest: {}", low_product);
}

fn real_ids() -> Vec<u32> {
    let file = File::open("./ids.txt").expect("could not open file.");
    let reader = BufReader::new(file);

    reader
        .lines()
        .map(|line| {
            line.expect("could not read line.")
                .parse::<u32>()
                .expect("line was not a number.")
        })
        .collect::<Vec<u32>>()
}

fn test_ids() -> Vec<u32> {
    vec![
        57, 57, 55, 57, 76, 78, 57, 45, 43, 78, 43, 76, 43, 78, 57, 45, 57, 76, 43, 43, 76,
    ]
}
