use anyhow::Result;
use aoc::get_input;
use std::time::Instant;

struct Input {
    instructions: Vec<(u8, i64)>,
}

fn parse(input: &str) -> Input {
    let mut instructions = Vec::with_capacity(input.len() / 4);
    for line in input.lines() {
        let line = line.trim().as_bytes();
        if line.is_empty() { continue; }
        
        let dir = line[0];
        let mut val = 0;
        for &b in &line[1..] {
            if b >= b'0' && b <= b'9' {
                val = val * 10 + (b - b'0') as i64;
            }
        }
        instructions.push((dir, val));
    }
    Input { instructions }
}

fn main() -> Result<()> {
    let input_data = get_input(2025, 1)?;

    let parse_start = Instant::now();
    let input = parse(&input_data);
    let parse_time = parse_start.elapsed();

    println!("--- Day 1: Secret Entrance ---");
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

fn part1(input: &Input) -> usize {
    let mut pos: i64 = 50;
    let mut count = 0;

    for &(dir, val) in &input.instructions {
        if dir == b'L' {
            pos -= val;
        } else {
            pos += val;
        }
        pos = pos.rem_euclid(100);
        
        if pos == 0 {
            count += 1;
        }
    }
    count
}

fn part2(input: &Input) -> usize {
    let mut pos: i64 = 50;
    let mut count: i64 = 0;

    for &(dir, val) in &input.instructions {
        if dir == b'R' {
            let next_pos = pos + val;
            count += next_pos.div_euclid(100) - pos.div_euclid(100);
            pos = next_pos;
        } else {
            let next_pos = pos - val;
            count += (pos - 1).div_euclid(100) - (next_pos - 1).div_euclid(100);
            pos = next_pos;
        }
    }
    count as usize
}