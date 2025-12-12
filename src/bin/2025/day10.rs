use anyhow::Result;
use aoc::get_input;
use std::time::Instant;

struct Machine {
    id: usize,
    target_lights: Vec<bool>,
    buttons: Vec<Vec<usize>>,
    target_voltage: Vec<usize>,
}

struct Input {
    machines: Vec<Machine>,
}

fn parse(input: &str) -> Input {
    let machines = input
        .lines()
        .map(|line| line.trim())
        .filter(|line| !line.is_empty())
        .enumerate()
        .map(|(id, line)| {
            // Format: [.##.] (3) (1,3) (2) ... {3,5,...}
            
            // 1. Target lights inside brackets
            let start_bracket = line.find('[').expect("Missing [ in input line");
            let end_bracket = line.find(']').expect("Missing ] in input line");
            let target_str = &line[start_bracket + 1..end_bracket];
            let target_lights: Vec<bool> = target_str.chars().map(|c| c == '#').collect();

            // 2. Remainder: buttons and joltage
            let remainder = &line[end_bracket + 1..];
            
            // Split buttons part and joltage part
            let (buttons_chunk, joltage_chunk) = if let Some(pos) = remainder.find('{') {
                (&remainder[..pos], Some(&remainder[pos..]))
            } else {
                (remainder, None)
            };
            
            // 3. Buttons inside parentheses
            let buttons: Vec<Vec<usize>> = buttons_chunk
                .split('(')
                .skip(1) // first element is empty or whitespace before first '('
                .map(|s| {
                    let close_paren = s.find(')').expect("Missing ) in button spec");
                    s[..close_paren]
                        .split(',')
                        .map(|num_str| num_str.trim())
                        .filter(|num_str| !num_str.is_empty())
                        .map(|num_str| num_str.parse().expect("Invalid number in button spec"))
                        .collect()
                })
                .collect();

            // 4. Joltage target inside curly braces
            let target_voltage = if let Some(chunk) = joltage_chunk {
                 let content = chunk.trim_matches(|c| c == '{' || c == '}');
                 content.split(',')
                    .map(|s| s.trim())
                    .filter(|s| !s.is_empty())
                    .map(|s| s.parse::<usize>().expect("Invalid joltage number"))
                    .collect()
            } else {
                 Vec::new()
            };
                
            Machine {
                id,
                target_lights,
                buttons,
                target_voltage,
            }
        })
        .collect();
    Input { machines }
}

/// Solves the minimum weight vector for Ax=b over GF(2).
/// Uses Gaussian Elimination and brute force over free variables.
fn solve_machine_part1(machine: &Machine) -> usize {
    let num_rows = machine.target_lights.len(); // number of lights (equations)
    let num_cols = machine.buttons.len(); // number of buttons (variables)
    
    // We use u128 to represent rows of the matrix. 
    // Bits 0..num_cols-1 represent coefficients for variables.
    // Bit num_cols represents the target value (augmented matrix).
    if num_cols >= 127 {
        panic!("Machine {} has too many buttons ({}) for u128 solver", machine.id, num_cols);
    }
    
    let target_bit = num_cols;
    let mut matrix = vec![0u128; num_rows];
    
    // Fill matrix with button effects (columns of A)
    // We transpose this into rows of A for Gaussian Elimination.
    // Row i corresponds to light i.
    for (btn_idx, button) in machine.buttons.iter().enumerate() {
        let bit = 1u128 << btn_idx;
        for &light_idx in button {
            if light_idx < num_rows {
                matrix[light_idx] |= bit;
            }
        }
    }
    
    // Add target vector (b) to the augmented matrix
    for (i, &is_on) in machine.target_lights.iter().enumerate() {
        if is_on {
            matrix[i] |= 1u128 << target_bit;
        }
    }
    
    // Gaussian Elimination to Row Reduced Echelon Form
    let mut pivot_row = 0;
    let mut free_cols = Vec::new();  // Stores indices of free variables
    
    // Map column index to the row index where it is a pivot (if any)
    let mut col_to_pivot_row = vec![None; num_cols];

    for c in 0..num_cols {
        // Find a row with a 1 in column c, starting from pivot_row
        if let Some(r) = (pivot_row..num_rows).find(|&r| (matrix[r] >> c) & 1 == 1) {
            matrix.swap(pivot_row, r);
            
            // Eliminate this column in all other rows (Gauss-Jordan)
            let pivot_val = matrix[pivot_row];
            for i in 0..num_rows {
                if i != pivot_row && (matrix[i] >> c) & 1 == 1 {
                    matrix[i] ^= pivot_val;
                }
            }
            
            col_to_pivot_row[c] = Some(pivot_row);
            pivot_row += 1;
        } else {
            // No pivot in this column -> it's a free variable
            free_cols.push(c);
        }
    }
    
    // Check for inconsistency (Row is 0...0|1)
    for r in pivot_row..num_rows {
        if (matrix[r] >> target_bit) & 1 == 1 {
            // System is inconsistent, impossible to solve
            return 0; 
        }
    }
    
    // Determine minimum presses by iterating all values for free variables
    let num_free = free_cols.len();
    
    let mut min_presses = usize::MAX;
    
    // There are 2^num_free solutions
    for i in 0..(1u64 << num_free) {
        let mut presses = 0;
        let mut sol_free_part = 0u128;
        
        // Assign values to free variables based on bits of i
        for (k, &col_idx) in free_cols.iter().enumerate() {
            if (i >> k) & 1 == 1 {
                sol_free_part |= 1u128 << col_idx;
                presses += 1;
            }
        }
        
        // Calculate values for pivot variables
        for c in 0..num_cols {
            if let Some(r) = col_to_pivot_row[c] {
                let row = matrix[r];
                let b = (row >> target_bit) & 1;
                
                // Calculate dot product of row coefficients and free variable assignments
                // Since we zeroed out other pivots in this row, only free vars contribute to the coefficient part.
                let dot_prod = (row & sol_free_part).count_ones() as u128 % 2;
                
                // x_pivot = b_row - (sum of free vars) = b ^ dot_prod in GF(2)
                if b ^ dot_prod == 1 {
                    presses += 1;
                }
            }
        }
        
        if presses < min_presses {
            min_presses = presses;
        }
    }
    
    if min_presses == usize::MAX { 0 } else { min_presses }
}

/// Solves the minimum L1 norm vector for Ax=b over Integers.
/// Uses Gaussian Elimination over Reals and recursive search for free variables.
fn solve_machine_part2(machine: &Machine) -> usize {
    let b = &machine.target_voltage;
    if b.is_empty() { return 0; }
    
    let m = b.len(); // rows (counters)
    let n = machine.buttons.len(); // cols (variables)
    
    // Build matrix for Ax=b
    // matrix is m x (n+1), last col is b
    let mut matrix = vec![vec![0.0f64; n + 1]; m];
    for (col, btn) in machine.buttons.iter().enumerate() {
        for &row in btn {
            if row < m {
                matrix[row][col] = 1.0;
            }
        }
    }
    for i in 0..m {
        matrix[i][n] = b[i] as f64;
    }
    
    // Gaussian Elimination to RREF
    let mut pivot_row = 0;
    let mut pivots = Vec::new(); // (col_idx, row_idx)
    let mut free_vars = Vec::new();
    
    for c in 0..n {
        if pivot_row >= m {
            free_vars.push(c);
            continue;
        }
        
        // Find pivot
        let mut best_r = None;
        for r in pivot_row..m {
            if matrix[r][c].abs() > 1e-9 {
                best_r = Some(r);
                break;
            }
        }
        
        if let Some(r) = best_r {
            matrix.swap(pivot_row, r);
            
            // Normalize
            let div = matrix[pivot_row][c];
            for k in c..=n {
                matrix[pivot_row][k] /= div;
            }
            
            // Eliminate
            for r2 in 0..m {
                if r2 != pivot_row {
                    let fac = matrix[r2][c];
                    if fac.abs() > 1e-9 {
                        for k in c..=n {
                            matrix[r2][k] -= fac * matrix[pivot_row][k];
                        }
                    }
                }
            }
            pivots.push((c, pivot_row));
            pivot_row += 1;
        } else {
            free_vars.push(c);
        }
    }
    
    // Check for inconsistency (0 = non-zero)
    for r in pivot_row..m {
        if matrix[r][n].abs() > 1e-9 {
            return 0; // Impossible
        }
    }
    
    // We need integer solutions >= 0.
    // The variables are constrained by x_j <= max(b) because A has non-negative entries (0 or 1).
    // Specifically, if a button increments ANY counter that has a target, x_j cannot exceed that target.
    // (Assuming no button has 0 effect on all active counters. If so, it shouldn't be pressed to minimize count, unless it's a pure free var with no effect, then x=0).
    let max_target = *b.iter().max().unwrap_or(&0);
    
    let mut min_presses = usize::MAX;
    let mut assignment = vec![0; free_vars.len()];
    
    solve_recursive(0, &free_vars, &mut assignment, &matrix, &pivots, max_target, &mut min_presses);
    
    if min_presses == usize::MAX { 0 } else { min_presses }
}

fn solve_recursive(
    idx: usize, 
    free_vars: &[usize], 
    assignment: &mut [usize], 
    matrix: &Vec<Vec<f64>>, 
    pivots: &[(usize, usize)],
    max_bound: usize,
    min_presses: &mut usize
) {
    if idx == free_vars.len() {
        // Calculate pivot variables based on free variables
        let mut total_presses = 0;
        for &val in assignment.iter() {
            total_presses += val;
        }
        
        for &(_, p_row) in pivots {
            let mut val = matrix[p_row][matrix[0].len() - 1]; // Start with RHS
            for (i, &f_col) in free_vars.iter().enumerate() {
                val -= matrix[p_row][f_col] * (assignment[i] as f64);
            }
            
            // Check non-negative
            if val < -1e-9 { return; }
            
            // Check integer
            let rounded = val.round();
            if (val - rounded).abs() > 1e-9 { return; }
            
            total_presses += rounded as usize;
        }
        
        if total_presses < *min_presses {
            *min_presses = total_presses;
        }
        return;
    }
    
    // Branch and bound
    let current_free_sum: usize = assignment[0..idx].iter().sum();
    if current_free_sum >= *min_presses { return; }
    
    // Iterate possible values for this free variable
    for val in 0..=max_bound {
        assignment[idx] = val;
        if current_free_sum + val >= *min_presses { break; }
        solve_recursive(idx + 1, free_vars, assignment, matrix, pivots, max_bound, min_presses);
    }
}

fn main() -> Result<()> {
    let input_data = get_input(2025, 10)?;
    
    let parse_start = Instant::now();
    let input = parse(&input_data);
    let parse_time = parse_start.elapsed();
    
    println!("--- Day 10 ---");
    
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
    input.machines.iter()
        .map(solve_machine_part1)
        .sum()
}

fn part2(input: &Input) -> usize {
    input.machines.iter()
        .map(solve_machine_part2)
        .sum()
}