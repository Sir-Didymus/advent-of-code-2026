use std::{
    collections::HashMap,
    fs::File,
    io::{BufRead, BufReader},
};

fn main() {
    let input_file = File::open("input.txt").unwrap();
    let reader = BufReader::new(input_file);

    // Maps from id -> number of occurrences
    let mut occurrences: HashMap<i32, i32> = HashMap::new();

    for line in reader.lines() {
        let id = line.unwrap().parse::<i32>().expect("Expected integer");

        occurrences
            .entry(id)
            .and_modify(|occurrences| *occurrences += 1)
            .or_insert(1);
    }

    // Convert to vec for sorting
    let mut occurrences: Vec<(i32, i32)> = occurrences.into_iter().collect();

    quick_sort(&mut occurrences);

    let len = occurrences.len();
    let answer1 = occurrences[len - 1].0 * occurrences[len - 2].0 * occurrences[len - 3].0;
    let answer2 = occurrences[0].0 * occurrences[1].0 * occurrences[2].0;

    println!("{:?}\n\n", occurrences);
    println!("Answer 1: {}", answer1);
    println!("Answer 2: {}", answer2);
}

fn quick_sort(vec: &mut Vec<(i32, i32)>) {
    quick_sort_range(vec, 0, vec.len() - 1);
}

fn quick_sort_range(vec: &mut Vec<(i32, i32)>, from: usize, to: usize) {
    if from == to {
        // Single element is already sorted
        return;
    }

    // Always pick middle element as pivot.
    // Random would be better but I've restricted myself to not use dependencies,
    // and random numbers are not implemented in the std...
    let pivot = from + (to - from) / 2;

    let pivot = partition(vec, from, to, pivot);

    if pivot > from {
        quick_sort_range(vec, from, pivot);
    }

    if pivot < to {
        quick_sort_range(vec, pivot + 1, to);
    }
}

// Hoare's Partition algorithm
// https://www.geeksforgeeks.org/dsa/hoare-s-partition-algorithm/
fn partition(vec: &mut [(i32, i32)], from: usize, to: usize, pivot: usize) -> usize {
    let mut i = from as isize - 1;
    let mut j = to as isize + 1;

    let p = vec[pivot].1;

    loop {
        loop {
            i += 1;

            if vec[i as usize].1 >= p {
                break;
            }
        }

        loop {
            j -= 1;

            if vec[j as usize].1 <= p {
                break;
            }
        }

        if i >= j {
            return j as usize;
        }

        vec.swap(i as usize, j as usize);
    }
}
