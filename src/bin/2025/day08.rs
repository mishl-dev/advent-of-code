use anyhow::Result;
use aoc::get_input;
use std::time::Instant;
use nalgebra::Point3;

type Pt = Point3<i64>;

struct Input {
    points: Vec<Pt>,
}

fn parse(input: &str) -> Input {
    let points = input
        .lines()
        .filter(|l| !l.is_empty())
        .map(|line| {
            let mut nums = [0i64; 3];
            let mut idx = 0;
            let bytes = line.as_bytes();
            let mut i = 0;
            while i < bytes.len() && idx < 3 {
                while i < bytes.len() && !bytes[i].is_ascii_digit() && bytes[i] != b'-' { i+=1; }
                let mut sign = 1;
                if i < bytes.len() && bytes[i] == b'-' { sign = -1; i+=1; }
                let mut val = 0;
                while i < bytes.len() && bytes[i].is_ascii_digit() {
                    val = val * 10 + (bytes[i] - b'0') as i64;
                    i+=1;
                }
                nums[idx] = val * sign;
                idx += 1;
            }
            Pt::new(nums[0], nums[1], nums[2])
        })
        .collect();
    Input { points }
}

fn main() -> Result<()> {
    let input_data = get_input(2025, 8)?;
    
    let parse_start = Instant::now();
    let input = parse(&input_data);
    let parse_time = parse_start.elapsed();
    
    println!("--- Day 8 ---");
    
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

struct Dsu {
    parent: Vec<usize>,
    size: Vec<usize>,
}
impl Dsu {
    fn new(n: usize) -> Self {
        Self { parent: (0..n).collect(), size: vec![1; n] }
    }
    fn find(&mut self, i: usize) -> usize {
        if self.parent[i] != i { self.parent[i] = self.find(self.parent[i]); }
        self.parent[i]
    }
    fn union(&mut self, i: usize, j: usize) -> bool {
        let r_i = self.find(i);
        let r_j = self.find(j);
        if r_i != r_j {
            if self.size[r_i] < self.size[r_j] {
                self.parent[r_i] = r_j;
                self.size[r_j] += self.size[r_i];
            } else {
                self.parent[r_j] = r_i;
                self.size[r_i] += self.size[r_j];
            }
            true
        } else { false }
    }
}

#[derive(Clone, Copy)]
struct Edge {
    dist: i64,
    u: u32,
    v: u32,
}

fn part1(input: &Input) -> usize {
    let n = input.points.len();
    let mut edges = Vec::with_capacity(n * (n - 1) / 2);
    
    for i in 0..n {
        let p1 = input.points[i];
        for j in (i + 1)..n {
            let diff = p1 - input.points[j];
            // manual calculation instead of .norm_squared() for integers
            let dist_sq = diff.x * diff.x + diff.y * diff.y + diff.z * diff.z;
            edges.push(Edge { dist: dist_sq, u: i as u32, v: j as u32 });
        }
    }
    
    let limit = 1000.min(edges.len());
    edges.select_nth_unstable_by_key(limit, |e| e.dist);
    
    let mut dsu = Dsu::new(n);
    for e in edges.iter().take(limit) {
        dsu.union(e.u as usize, e.v as usize);
    }
    
    let mut sizes = Vec::with_capacity(n);
    let mut seen_roots = vec![false; n];
    for i in 0..n {
        let root = dsu.find(i);
        if !seen_roots[root] {
            sizes.push(dsu.size[root]);
            seen_roots[root] = true;
        }
    }
    sizes.sort_unstable_by(|a, b| b.cmp(a));
    
    if sizes.len() >= 3 {
        sizes[0] * sizes[1] * sizes[2]
    } else {
        sizes.iter().product()
    }
}

fn part2(input: &Input) -> usize {
    let n = input.points.len();
    let mut edges = Vec::with_capacity(n * (n - 1) / 2);
    for i in 0..n {
        let p1 = input.points[i];
        for j in (i + 1)..n {
            let diff = p1 - input.points[j];
            let dist_sq = diff.x * diff.x + diff.y * diff.y + diff.z * diff.z;
            edges.push(Edge { dist: dist_sq, u: i as u32, v: j as u32 });
        }
    }
    
    edges.sort_unstable_by_key(|e| e.dist);
    
    let mut dsu = Dsu::new(n);
    let mut components = n;
    
    for e in edges {
        if dsu.union(e.u as usize, e.v as usize) {
            components -= 1;
            if components == 1 {
                return (input.points[e.u as usize].x * input.points[e.v as usize].x) as usize;
            }
        }
    }
    0
}