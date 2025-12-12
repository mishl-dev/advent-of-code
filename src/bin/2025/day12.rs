use anyhow::Result;
use aoc::get_input;
use itertools::Itertools;
use rayon::prelude::*;
use std::collections::HashSet;
use std::time::Instant;

#[derive(Clone)]
struct Variant {
    rows: Vec<u64>, // bitmask for rows
    h: usize,
    w: usize,
    area: usize,
}

struct Task {
    w: usize,
    h: usize,
    pieces: Vec<usize>, // sorted list of piece ids
}

struct Input {
    shapes: Vec<Vec<Variant>>,
    tasks: Vec<Task>,
}

fn main() -> Result<()> {
    let input_data = get_input(2025, 12)?;
    let start = Instant::now();

    let input = parse(&input_data);
    let parse_time = start.elapsed();
    
    println!("--- Day 12: Christmas Tree Farm ---");

    let p1_start = Instant::now();
    let p1 = part1(&input);
    let p1_time = p1_start.elapsed();
    println!("Part 1: {} (took {:?})", p1, p1_time);
    println!("Part 2: There isn't one.");
    
    println!("\nTimings:");
    println!("  Parse: {:?}", parse_time);
    println!("  Total: {:?}", start.elapsed());

    Ok(())
}

fn parse(input: &str) -> Input {
    let mut shapes: Vec<Vec<Variant>> = Vec::new();
    let mut tasks = Vec::new();
    let mut lines = input.lines().map(|l| l.trim()).filter(|l| !l.is_empty()).peekable();

    while let Some(line) = lines.peek() {
        if line.contains(':') && line.contains('x') { 
            // parsing the box dimensions
            let (dim, counts) = line.split_once(':').unwrap();
            let (w, h) = dim.split_once('x').map(|(w, h)| (w.parse().unwrap(), h.parse().unwrap())).unwrap();
            
            // expand counts to a list of ids, sort largest area first so we fail fast
            let pieces = counts.split_whitespace()
                .map(|n| n.parse::<usize>().unwrap())
                .enumerate()
                .flat_map(|(id, count)| std::iter::repeat(id).take(count))
                .sorted_by_key(|&id| std::cmp::Reverse(shapes[id][0].area))
                .collect();

            tasks.push(Task { w, h, pieces });
            lines.next();
        } else { 
            // parsing shape definition
            lines.next(); // skip the "id:" line
            let mut points: Vec<(i32, i32)> = Vec::new();
            let mut r = 0;
            while let Some(l) = lines.peek() {
                if l.contains(':') { break; }
                lines.next().unwrap().chars().enumerate()
                    .filter(|(_, c)| *c == '#')
                    .for_each(|(c, _)| points.push((c as i32, r)));
                r += 1;
            }
            shapes.push(generate_variants(points));
        }
    }
    Input { shapes, tasks }
}

fn generate_variants(mut points: Vec<(i32, i32)>) -> Vec<Variant> {
    let mut seen = HashSet::new();
    let mut variants = Vec::new();

    // 4 rotations, 2 flips
    for _ in 0..4 {
        for _ in 0..2 {
            // shove everything to 0,0
            let min_x = points.iter().map(|p| p.0).min().unwrap_or(0);
            let min_y = points.iter().map(|p| p.1).min().unwrap_or(0);
            
            let norm = points.iter().map(|p| (p.0 - min_x, p.1 - min_y)).collect_vec();
            let w = (norm.iter().map(|p| p.0).max().unwrap() + 1) as usize;
            let h = (norm.iter().map(|p| p.1).max().unwrap() + 1) as usize;

            // map coords to bitmask rows
            let mut rows = vec![0u64; h];
            for p in &norm { rows[p.1 as usize] |= 1 << p.0; }

            if seen.insert(rows.clone()) {
                variants.push(Variant { rows, h, w, area: norm.len() });
            }
            // flip x axis
            points = points.iter().map(|&(x, y)| (-x, y)).collect();
        }
        // rotate 90 degrees
        points = points.iter().map(|&(x, y)| (y, -x)).collect();
    }
    variants
}

fn part1(input: &Input) -> usize {
    // parallel iterator goes brrr
    input.tasks.par_iter()
        .filter(|t| solve(t, &input.shapes))
        .count()
}

fn solve(task: &Task, shapes: &[Vec<Variant>]) -> bool {
    // if pieces are bigger than the box dont bother
    if task.pieces.iter().map(|&id| shapes[id][0].area).sum::<usize>() > task.w * task.h {
        return false;
    }
    // cant handle wide boxes cuz u64
    if task.w > 64 { return false; } 

    let mut board = vec![0u64; task.h];
    backtrack(task, shapes, &mut board, 0, 0)
}

fn backtrack(
    task: &Task, 
    shapes: &[Vec<Variant>], 
    board: &mut [u64], 
    idx: usize, 
    min_linear_pos: usize
) -> bool {
    // if we placed everything, we good
    if idx >= task.pieces.len() { return true; }

    let pid = task.pieces[idx];
    // if next piece is same type as prev force order to stop checking same thing twice
    let start_pos = if idx > 0 && task.pieces[idx - 1] == pid { min_linear_pos } else { 0 };

    for var in &shapes[pid] {
        let max_r = task.h.saturating_sub(var.h);
        
        // iterate possible spots
        for r in (start_pos / task.w)..=max_r {
            let start_c = if r == start_pos / task.w { start_pos % task.w } else { 0 };
            let max_c = task.w.saturating_sub(var.w);
            
            for c in start_c..=max_c {
                // check collision using bitwise AND
                if (0..var.h).all(|i| (board[r + i] & (var.rows[i] << c)) == 0) {
                    // set bits
                    (0..var.h).for_each(|i| board[r + i] |= var.rows[i] << c);
                    
                    if backtrack(task, shapes, board, idx + 1, r * task.w + c) { return true; }
                    
                    // unset bits (backtrack)
                    (0..var.h).for_each(|i| board[r + i] &= !(var.rows[i] << c));
                }
            }
        }
    }
    false
}