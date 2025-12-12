use anyhow::Result;
use aoc::get_input;
use std::time::Instant;
use nalgebra::Point2;

type Pt = Point2<i64>;

struct Input {
    points: Vec<Pt>,
}

struct Rect {
    min: Pt,
    max: Pt,
}
impl Rect {
    fn from_points(p1: Pt, p2: Pt) -> Self {
        Self {
            min: Pt::new(p1.x.min(p2.x), p1.y.min(p2.y)),
            max: Pt::new(p1.x.max(p2.x), p1.y.max(p2.y)),
        }
    }
    fn area(&self) -> i64 {
        (self.max.x - self.min.x + 1) * (self.max.y - self.min.y + 1)
    }
}

struct Polygon {
    vertices: Vec<Pt>,
    bbox_min: Pt,
    bbox_max: Pt,
}

impl Polygon {
    fn new(vertices: Vec<Pt>) -> Self {
        let mut min_x = i64::MAX; let mut min_y = i64::MAX;
        let mut max_x = i64::MIN; let mut max_y = i64::MIN;
        for p in &vertices {
            if p.x < min_x { min_x = p.x; }
            if p.x > max_x { max_x = p.x; }
            if p.y < min_y { min_y = p.y; }
            if p.y > max_y { max_y = p.y; }
        }
        Self { 
            vertices, 
            bbox_min: Pt::new(min_x, min_y), 
            bbox_max: Pt::new(max_x, max_y) 
        }
    }

    fn contains(&self, rect: &Rect) -> bool {
        if rect.max.x < self.bbox_min.x || rect.min.x > self.bbox_max.x ||
           rect.max.y < self.bbox_min.y || rect.min.y > self.bbox_max.y {
            return false;
        }

        self.contains_center(rect) && !self.intersects_interior(rect)
    }

    fn contains_center(&self, rect: &Rect) -> bool {
        let cx = rect.min.x + rect.max.x;
        let cy = rect.min.y + rect.max.y;
        
        let mut inside = false;
        let n = self.vertices.len();
        
        for i in 0..n {
            let p1 = self.vertices[i];
            let p2 = self.vertices[(i + 1) % n];
            let x1 = p1.x * 2; let y1 = p1.y * 2;
            let x2 = p2.x * 2; let y2 = p2.y * 2;

            if (x1 == x2 && x1 == cx && cy >= y1.min(y2) && cy <= y1.max(y2)) ||
               (y1 == y2 && y1 == cy && cx >= x1.min(x2) && cx <= x1.max(x2)) {
                return true;
            }

            if x1 == x2 {
                if cy >= y1.min(y2) && cy < y1.max(y2) {
                    if x1 > cx { inside = !inside; }
                }
            }
        }
        inside
    }

    fn intersects_interior(&self, rect: &Rect) -> bool {
        let n = self.vertices.len();
        for i in 0..n {
            let p1 = self.vertices[i];
            let p2 = self.vertices[(i + 1) % n];

            if p1.x == p2.x {
                if p1.x > rect.min.x && p1.x < rect.max.x {
                    let min_y = p1.y.min(p2.y).max(rect.min.y);
                    let max_y = p1.y.max(p2.y).min(rect.max.y);
                    if min_y < max_y { return true; }
                }
            } else {
                if p1.y > rect.min.y && p1.y < rect.max.y {
                    let min_x = p1.x.min(p2.x).max(rect.min.x);
                    let max_x = p1.x.max(p2.x).min(rect.max.x);
                    if min_x < max_x { return true; }
                }
            }
        }
        false
    }
}

fn parse(input: &str) -> Input {
    let points = input.lines().filter(|l| !l.is_empty()).map(|line| {
        let (s1, s2) = line.split_once(',').unwrap();
        Pt::new(s1.trim().parse().unwrap(), s2.trim().parse().unwrap())
    }).collect();
    Input { points }
}

fn main() -> Result<()> {
    let input_data = get_input(2025, 9)?;
    
    let parse_start = Instant::now();
    let input = parse(&input_data);
    let parse_time = parse_start.elapsed();
    
    println!("--- Day 9 ---");
    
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
    let pts = &input.points;
    let mut max_area = 0;
    for (i, p1) in pts.iter().enumerate() {
        for p2 in &pts[i + 1..] {
            let w = (p1.x - p2.x).abs() + 1;
            let h = (p1.y - p2.y).abs() + 1;
            max_area = max_area.max(w * h);
        }
    }
    max_area as usize
}

fn part2(input: &Input) -> usize {
    let pts = &input.points;
    let poly = Polygon::new(pts.clone());
    
    let mut candidates = Vec::with_capacity(pts.len() * pts.len() / 2);
    for (i, p1) in pts.iter().enumerate() {
        for p2 in &pts[i + 1..] {
            candidates.push(Rect::from_points(*p1, *p2));
        }
    }
    
    candidates.sort_unstable_by(|a, b| b.area().cmp(&a.area()));
    
    for rect in candidates {
        if poly.contains(&rect) {
            return rect.area() as usize;
        }
    }
    0
}