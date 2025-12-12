use anyhow::Result;
use aoc::get_input;
use std::time::Instant;
use wide::u16x8;

struct Input {
    banks: Vec<Vec<u8>>,
}

fn parse(input: &str) -> Input {
    let banks = input
        .lines()
        .map(|line| line.trim())
        .filter(|line| !line.is_empty())
        .map(|line| line.bytes().map(|b| b - b'0').collect())
        .collect();
    Input { banks }
}

fn main() -> Result<()> {
    let input_data = get_input(2025, 3)?;

    let parse_start = Instant::now();
    let input = parse(&input_data);
    let parse_time = parse_start.elapsed();

    println!("--- Day 3: Lobby ---");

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

fn compute_max_after(digits: &[u8]) -> Vec<u8> {
    let n = digits.len();
    let mut max_after = vec![0; n];
    let mut current_max = 0;
    for i in (0..n).rev() {
        max_after[i] = current_max;
        current_max = current_max.max(digits[i]);
    }
    max_after
}

fn part1(input: &Input) -> u64 {
    let mut total = 0u64;

    for digits in &input.banks {
        let n = digits.len();
        let max_after = compute_max_after(digits);
        
        let mut max_joltage = 0u64;
        
        let mut i = 0;
        // Process 8 elements at a time
        while i + 8 <= n - 1 {
            let d_arr: [u8; 8] = digits[i..i+8].try_into().unwrap();
            let m_arr: [u8; 8] = max_after[i..i+8].try_into().unwrap();
            
            let d_vec: u16x8 = u16x8::new(d_arr.map(|x| x as u16));
            let m_vec: u16x8 = u16x8::new(m_arr.map(|x| x as u16));
            
            let res = d_vec * 10 + m_vec;
            
            let arr: [u16; 8] = res.into();
            for &val in &arr {
                if (val as u64) > max_joltage {
                    max_joltage = val as u64;
                }
            }
            
            i += 8;
        }

        for j in i..n-1 {
            let joltage = digits[j] as u64 * 10 + max_after[j] as u64;
            max_joltage = max_joltage.max(joltage);
        }

        total += max_joltage;
    }

    total
}

fn part2(input: &Input) -> u64 {
    let mut total = 0u64;

    for digits in &input.banks {
        let n = digits.len();
        let mut result = 0u64;
        let mut start_pos = 0;

        for pos in 0..12 {
            let search_end = n - (12 - pos);
            let mut max_digit = 0;
            let mut max_pos = start_pos;
            
            for i in start_pos..=search_end {
                if digits[i] > max_digit {
                    max_digit = digits[i];
                    max_pos = i;
                }
                if max_digit == 9 { break; }
            }

            result = result * 10 + max_digit as u64;
            start_pos = max_pos + 1;
        }
        total += result;
    }

    total
}