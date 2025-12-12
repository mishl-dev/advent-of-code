use anyhow::{Context, Result};
use aoc::get_input;
use std::collections::HashMap;
use std::time::Instant;

struct Input {
    // adjacency list where index is node ID and value is list of neighbor IDs
    adj: Vec<Vec<usize>>,
    // map from node name to node ID
    names: HashMap<String, usize>,
}

fn parse(input: &str) -> Input {
    let mut names: HashMap<String, usize> = HashMap::new();
    let mut adj: Vec<Vec<usize>> = Vec::new();

    for line in input.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let (src_str, dest_part) = match line.split_once(':') {
            Some(parts) => parts,
            None => continue,
        };

        let src_str = src_str.trim();
        
        // get or create ID for source
        let src_id = if let Some(&id) = names.get(src_str) {
            id
        } else {
            let id = names.len();
            names.insert(src_str.to_string(), id);
            adj.push(Vec::new());
            id
        };

        // parse destinations
        for dest_str in dest_part.split_whitespace() {
            let dest_id = if let Some(&id) = names.get(dest_str) {
                id
            } else {
                let id = names.len();
                names.insert(dest_str.to_string(), id);
                adj.push(Vec::new());
                id
            };
            adj[src_id].push(dest_id);
        }
    }

    Input { adj, names }
}

const NOT_COMPUTED: usize = usize::MAX;

fn count_paths(
    current: usize,
    target: usize,
    adj: &[Vec<usize>],
    memo: &mut [usize],
) -> usize {
    if current == target {
        return 1;
    }
    // return cached result if available
    if memo[current] != NOT_COMPUTED {
        return memo[current];
    }

    let mut total = 0;
    // iterate over neighbors using integer IDs
    for &neighbor in &adj[current] {
        total += count_paths(neighbor, target, adj, memo);
    }

    // cache the result
    memo[current] = total;
    total
}

fn main() -> Result<()> {
    let input_data = get_input(2025, 11)?;

    let parse_start = Instant::now();
    let input = parse(&input_data);
    let parse_time = parse_start.elapsed();

    println!("--- Day 11 ---");

    let part1_start = Instant::now();
    let part1_result = part1(&input)?;
    let part1_time = part1_start.elapsed();
    println!("Part 1: {} (took {:?})", part1_result, part1_time);

    let part2_start = Instant::now();
    let part2_result = part2(&input)?;
    let part2_time = part2_start.elapsed();
    println!("Part 2: {} (took {:?})", part2_result, part2_time);

    println!("\nTimings:");
    println!("  Parse:  {:?}", parse_time);
    println!("  Part 1: {:?}", part1_time);
    println!("  Part 2: {:?}", part2_time);
    println!("  Total:  {:?}", parse_time + part1_time + part2_time);

    Ok(())
}

fn part1(input: &Input) -> Result<usize> {
    let start = *input.names.get("you").context("Node 'you' not found")?;
    let end = *input.names.get("out").context("Node 'out' not found")?;

    // memoization table: index corresponds to node ID
    let mut memo = vec![NOT_COMPUTED; input.adj.len()];
    Ok(count_paths(start, end, &input.adj, &mut memo))
}

fn part2(input: &Input) -> Result<usize> {
    // determine start node ("svr" or fallback to "you")
    let start = *input
        .names
        .get("svr")
        .or_else(|| input.names.get("you"))
        .context("Neither 'svr' nor 'you' found")?;
    
    let end = *input.names.get("out").context("Node 'out' not found")?;
    let dac = *input.names.get("dac").context("Node 'dac' not found")?;
    let fft = *input.names.get("fft").context("Node 'fft' not found")?;

    // reusable memoization buffer
    let mut memo = vec![NOT_COMPUTED; input.adj.len()];

    // path combination 1: start -> dac -> fft -> end
    // note: we must reset memo between segments because the 'target' changes.
    // however, for the same (start, target) pair, memoization holds.
    
    memo.fill(NOT_COMPUTED);
    let s_to_d = count_paths(start, dac, &input.adj, &mut memo);
    
    memo.fill(NOT_COMPUTED);
    let d_to_f = count_paths(dac, fft, &input.adj, &mut memo);
    
    memo.fill(NOT_COMPUTED);
    let f_to_e = count_paths(fft, end, &input.adj, &mut memo);
    
    let paths_via_dac_then_fft = s_to_d * d_to_f * f_to_e;

    // path combination 2: start -> fft -> dac -> end
    
    memo.fill(NOT_COMPUTED);
    let s_to_f = count_paths(start, fft, &input.adj, &mut memo);
    
    memo.fill(NOT_COMPUTED);
    let f_to_d = count_paths(fft, dac, &input.adj, &mut memo);
    
    memo.fill(NOT_COMPUTED);
    let d_to_e = count_paths(dac, end, &input.adj, &mut memo);

    let paths_via_fft_then_dac = s_to_f * f_to_d * d_to_e;

    Ok(paths_via_dac_then_fft + paths_via_fft_then_dac)
}