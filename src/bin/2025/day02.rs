use anyhow::Result;
use aoc::get_input;
use std::time::Instant;

struct Input {
    ranges: Vec<(u64, u64)>,
}

fn parse(input: &str) -> Input {
    let mut ranges = Vec::new();
    let bytes = input.trim().as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        let mut start = 0u64;
        while i < bytes.len() && bytes[i].is_ascii_digit() {
            start = start * 10 + (bytes[i] - b'0') as u64;
            i += 1;
        }
        if i < bytes.len() && bytes[i] == b'-' { i += 1; }
        
        let mut end = 0u64;
        while i < bytes.len() && bytes[i].is_ascii_digit() {
            end = end * 10 + (bytes[i] - b'0') as u64;
            i += 1;
        }
        ranges.push((start, end));
        
        // skip comma
        while i < bytes.len() && !bytes[i].is_ascii_digit() { i += 1; }
    }
    Input { ranges }
}

fn main() -> Result<()> {
    let input_data = get_input(2025, 2)?;

    let parse_start = Instant::now();
    let input = parse(&input_data);
    let parse_time = parse_start.elapsed();

    println!("--- Day 2: Gift Shop ---");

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
    if ranges.is_empty() { return vec![]; }
    let mut sorted = ranges.to_vec();
    sorted.sort_unstable_by_key(|r| r.0);
    
    let mut merged = Vec::with_capacity(sorted.len());
    let (mut curr_start, mut curr_end) = sorted[0];
    
    for &(next_start, next_end) in &sorted[1..] {
        if next_start <= curr_end + 1 {
            curr_end = curr_end.max(next_end);
        } else {
            merged.push((curr_start, curr_end));
            curr_start = next_start;
            curr_end = next_end;
        }
    }
    merged.push((curr_start, curr_end));
    merged
}

fn part1(input: &Input) -> u64 {
    let merged = merge_ranges(&input.ranges);
    let max_val = merged.last().map(|&(_, e)| e).unwrap_or(0);
    // Approximate log10
    let max_digits = if max_val == 0 { 1 } else { max_val.ilog10() as usize + 1 };
    
    let mut sum = 0u64;
    
    // Precompute powers of 10
    let powers: Vec<u64> = (0..=max_digits as u32).map(|e| 10u64.pow(e)).collect();
    
    for pattern_len in 1..=(max_digits / 2) {
        let multiplier = powers[pattern_len];
        let valid_start = if pattern_len == 1 { 1 } else { powers[pattern_len - 1] };
        let valid_end = multiplier - 1;
        let factor = multiplier + 1;
        
        for &(start, end) in &merged {
            // Integer division optimization: compiler handles this well for u64
            let p_start = (start + factor - 1) / factor;
            let p_end = end / factor;
            
            let s = p_start.max(valid_start);
            let e = p_end.min(valid_end);
            
            if s <= e {
                let count = e - s + 1;
                // Arithmetic series sum
                let pattern_sum = count * (s + e) / 2;
                sum += factor * pattern_sum;
            }
        }
    }
    sum
}

fn part2(input: &Input) -> u64 {
    let merged = merge_ranges(&input.ranges);
    let max_val = merged.last().map(|&(_, e)| e).unwrap_or(0);
    let max_digits = if max_val == 0 { 1 } else { max_val.ilog10() as usize + 1 };
    
    let mut valid_numbers: Vec<u64> = Vec::with_capacity(10000);
    let powers: Vec<u64> = (0..=max_digits as u32).map(|e| 10u64.pow(e)).collect();

    for pattern_len in 1..=(max_digits / 2) {
        let multiplier = powers[pattern_len];
        let valid_start = if pattern_len == 1 { 1 } else { powers[pattern_len - 1] };
        let valid_end = multiplier - 1;
        
        let mut num_reps = 2;
        let mut total_digits = pattern_len * num_reps;
        
        while total_digits <= max_digits {
            // Calculate factor: 1 + m + m^2 ...
            let mut factor = 0u64;
            let mut p_pow = 1u64;
            for _ in 0..num_reps {
                factor += p_pow;
                p_pow *= multiplier;
            }
            
            for &(start, end) in &merged {
                let p_start = (start + factor - 1) / factor;
                let p_end = end / factor;
                
                let s = p_start.max(valid_start);
                let e = p_end.min(valid_end);
                
                if s <= e {
                    valid_numbers.extend((s..=e).map(|x| x * factor));
                }
            }
            
            num_reps += 1;
            total_digits = pattern_len * num_reps;
        }
    }
    
    valid_numbers.sort_unstable();
    valid_numbers.dedup();
    valid_numbers.iter().sum()
}