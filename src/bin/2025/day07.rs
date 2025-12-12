use anyhow::Result;
use aoc::get_input;
use std::time::Instant;

struct Input {
    grid: Vec<u8>,
    width: usize,
    height: usize,
    start: (usize, usize),
}

fn parse(input: &str) -> Input {
    let lines: Vec<&str> = input.lines().filter(|l| !l.is_empty()).collect();
    let height = lines.len();
    let width = lines[0].len();
    let mut grid = Vec::with_capacity(width * height);
    let mut start = (0, 0);

    for (r, line) in lines.iter().enumerate() {
        let bytes = line.as_bytes();
        for (c, &b) in bytes.iter().enumerate() {
            if b == b'S' { start = (r, c); }
            grid.push(b);
        }
    }
    Input { grid, width, height, start }
}

fn main() -> Result<()> {
    let input_data = get_input(2025, 7)?;
    
    let parse_start = Instant::now();
    let input = parse(&input_data);
    let parse_time = parse_start.elapsed();
    
    println!("--- Day 7 ---");
    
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
    let mut beams = vec![false; input.width];
    let mut next_beams = vec![false; input.width];
    
    beams[input.start.1] = true;
    let mut split_count = 0;

    for r in input.start.0..input.height {
        let row_offset = r * input.width;
        let mut any_beam = false;
        
        next_beams.fill(false);

        for c in 0..input.width {
            if !beams[c] { continue; }
            
            let cell = input.grid[row_offset + c];
            if cell == b'^' {
                split_count += 1;
                if c > 0 { next_beams[c - 1] = true; }
                if c + 1 < input.width { next_beams[c + 1] = true; }
            } else {
                next_beams[c] = true;
            }
            any_beam = true;
        }
        
        if !any_beam { break; }
        beams.copy_from_slice(&next_beams);
    }
    split_count
}

fn part2(input: &Input) -> usize {
    let mut counts = vec![0usize; input.width];
    let mut next_counts = vec![0usize; input.width];
    
    counts[input.start.1] = 1;

    for r in input.start.0..input.height {
        let row_offset = r * input.width;
        next_counts.fill(0);
        let mut any_active = false;

        for c in 0..input.width {
            let count = counts[c];
            if count == 0 { continue; }
            any_active = true;

            let cell = input.grid[row_offset + c];
            if cell == b'^' {
                if c > 0 { next_counts[c - 1] += count; }
                if c + 1 < input.width { next_counts[c + 1] += count; }
            } else {
                next_counts[c] += count;
            }
        }
        if !any_active { break; }
        counts.copy_from_slice(&next_counts);
    }
    
    counts.iter().sum()
}