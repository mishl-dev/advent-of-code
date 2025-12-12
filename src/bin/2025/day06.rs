use anyhow::Result;
use aoc::get_input;
use std::time::Instant;

struct Grid {
    cells: Vec<u8>,
    width: usize,
    height: usize,
}

struct Input {
    grid: Grid,
    blocks: Vec<(usize, usize)>,
}

fn parse(input: &str) -> Input {
    let lines: Vec<&str> = input.lines().collect();
    if lines.is_empty() {
        return Input { grid: Grid { cells: vec![], width: 0, height: 0 }, blocks: vec![] };
    }
    let width = lines.iter().map(|l| l.len()).max().unwrap_or(0);
    let height = lines.len();
    let mut cells = vec![b' '; width * height];
    
    for (y, line) in lines.iter().enumerate() {
        let bytes = line.as_bytes();
        for (x, &b) in bytes.iter().enumerate() {
            cells[y * width + x] = b;
        }
    }
    let grid = Grid { cells, width, height };

    let mut blocks = Vec::new();
    let mut in_block = false;
    let mut start_col = 0;

    for x in 0..width {
        let mut is_empty = true;
        for y in 0..height {
            if grid.cells[y * width + x] != b' ' {
                is_empty = false;
                break;
            }
        }
        if !is_empty {
            if !in_block { in_block = true; start_col = x; }
        } else {
            if in_block { in_block = false; blocks.push((start_col, x)); }
        }
    }
    if in_block { blocks.push((start_col, width)); }
    
    Input { grid, blocks }
}

fn main() -> Result<()> {
    let input_data = get_input(2025, 6)?;
    
    let parse_start = Instant::now();
    let input = parse(&input_data);
    let parse_time = parse_start.elapsed();
    
    println!("--- Day 6 ---");
    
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

fn parse_num(s: &[u8]) -> Option<usize> {
    let mut val = 0;
    let mut has_digit = false;
    for &b in s {
        if b >= b'0' && b <= b'9' {
            val = val * 10 + (b - b'0') as usize;
            has_digit = true;
        }
    }
    if has_digit { Some(val) } else { None }
}

fn part1(input: &Input) -> usize {
    let mut total = 0;
    let g = &input.grid;
    
    for &(start, end) in &input.blocks {
        let mut op_char = b' ';
        let mut op_y = 0;
        
        'search: for y in (0..g.height).rev() {
            for x in start..end {
                let c = g.cells[y * g.width + x];
                if c == b'+' || c == b'*' {
                    op_char = c;
                    op_y = y;
                    break 'search;
                }
            }
        }
        if op_char == b' ' { continue; }
        
        let mut sum = 0;
        let mut prod = 1;
        let mut count = 0;

        for y in 0..op_y {
            let row_start = y * g.width + start;
            let row_slice = &g.cells[row_start..row_start + (end - start)];
            
            let mut s = 0;
            while s < row_slice.len() && row_slice[s] == b' ' { s += 1; }
            let mut e = row_slice.len();
            while e > s && row_slice[e-1] == b' ' { e -= 1; }
            
            if s < e {
                if let Some(val) = parse_num(&row_slice[s..e]) {
                    if op_char == b'+' { sum += val; } else { prod *= val; }
                    count += 1;
                }
            }
        }
        
        if count > 0 {
            total += if op_char == b'+' { sum } else { prod };
        }
    }
    total
}

fn part2(input: &Input) -> usize {
    let mut total = 0;
    let g = &input.grid;
    
    for &(start, end) in &input.blocks {
        let mut op_char = b' ';
        
        'search: for y in 0..g.height {
            for x in start..end {
                let c = g.cells[y * g.width + x];
                if c == b'+' || c == b'*' {
                    op_char = c;
                    break 'search;
                }
            }
        }
        if op_char == b' ' { continue; }

        let mut sum = 0;
        let mut prod = 1;
        let mut count = 0;

        for x in start..end {
            let mut val = 0;
            let mut has_digit = false;
            for y in 0..g.height {
                let c = g.cells[y * g.width + x];
                if c >= b'0' && c <= b'9' {
                    val = val * 10 + (c - b'0') as usize;
                    has_digit = true;
                }
            }
            if has_digit {
                if op_char == b'+' { sum += val; } else { prod *= val; }
                count += 1;
            }
        }
        
        if count > 0 {
            total += if op_char == b'+' { sum } else { prod };
        }
    }
    total
}