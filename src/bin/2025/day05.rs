use anyhow::Result;
use aoc::get_input;
use std::time::Instant;

struct Input {
    ranges: Vec<(u64, u64)>,
    ingredients: Vec<u64>,
}

fn parse(input: &str) -> Input {
    let mut lines = input.lines();
    let mut ranges = Vec::new();
    let mut ingredients = Vec::new();
    
    for line in lines.by_ref() {
        let line = line.trim();
        if line.is_empty() { break; }
        let mut parts = line.split('-');
        let start = parts.next().unwrap().parse().unwrap();
        let end = parts.next().unwrap().parse().unwrap();
        ranges.push((start, end));
    }
    
    for line in lines {
        let line = line.trim();
        if !line.is_empty() {
            ingredients.push(line.parse().unwrap());
        }
    }
    
    Input { ranges, ingredients }
}

fn main() -> Result<()> {
    let input_data = get_input(2025, 5)?;
    
    let parse_start = Instant::now();
    let input = parse(&input_data);
    let parse_time = parse_start.elapsed();
    
    println!("--- Day 5 ---");
    
    let part1_start = Instant::now();
    let part1_result = part1(&input);
    let part1_time = part1_start.elapsed();
    println!("Part 1: {} (took {:?})", part1_result, part1_time);
    
    let part2_start = Instant::now();
    let part2_result = part2(&input);
    let part2_time = part2_start.elapsed();
    println!("Part 2: {} (took {:?})", part2_result, part2_time);
    
    println!("\nTimings:");
    println!("  Parse: {:?}", parse_time);
    println!("  Part 1: {:?}", part1_time);
    println!("  Part 2: {:?}", part2_time);
    println!("  Total: {:?}", parse_time + part1_time + part2_time);
    
    Ok(())
}

fn merge_ranges(ranges: &[(u64, u64)]) -> Vec<(u64, u64)> {
    let mut sorted = ranges.to_vec();
    sorted.sort_unstable_by_key(|r| r.0);
    let mut merged = Vec::with_capacity(sorted.len());
    if sorted.is_empty() { return merged; }
    
    let (mut c_start, mut c_end) = sorted[0];
    for &(start, end) in &sorted[1..] {
        if start <= c_end + 1 {
            c_end = c_end.max(end);
        } else {
            merged.push((c_start, c_end));
            c_start = start;
            c_end = end;
        }
    }
    merged.push((c_start, c_end));
    merged
}

fn part1(input: &Input) -> usize {
    let merged = merge_ranges(&input.ranges);
    let mut ings = input.ingredients.clone();
    ings.sort_unstable();
    
    let mut count = 0;
    let mut r_idx = 0;
    
    for &val in &ings {
        while r_idx < merged.len() && merged[r_idx].1 < val {
            r_idx += 1;
        }
        if r_idx >= merged.len() { break; }
        
        if val >= merged[r_idx].0 {
            count += 1;
        }
    }
    count
}

fn part2(input: &Input) -> usize {
    let merged = merge_ranges(&input.ranges);
    merged.iter().map(|(s, e)| (e - s + 1) as usize).sum()
}