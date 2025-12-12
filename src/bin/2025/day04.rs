use anyhow::Result;
use aoc::get_input;
use std::time::Instant;
use std::mem::MaybeUninit;

#[cfg(target_arch = "x86_64")]
use std::arch::x86_64::*;

const MAX_GRID_SIZE: usize = 32 * 1024;

struct Input<'a> {
    grid: &'a [u8],
    width: usize,
    height: usize,
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
unsafe fn parse_avx2<'a>(input: &str, buffer: &'a mut [u8]) -> Input<'a> {
    let bytes = input.as_bytes();
    // find width
    let mut width = 0;
    while width < bytes.len() && bytes[width] != b'\n' { width += 1; }
    if width > 0 && bytes[width] == b'\n' && width > 0 && bytes[width-1] == b'\r' {
        width -= 1;
    }
    
    let height = input.lines().count(); 
    
    let padded_width = width + 2;
    let padded_height = height + 2;
    
    let v_at = _mm256_set1_epi8(b'@' as i8);
    let v_one = _mm256_set1_epi8(1);
    
    // zero out buffer (up to needed size)
    let needed = padded_width * padded_height;
    unsafe {
        std::ptr::write_bytes(buffer.as_mut_ptr(), 0, needed + 64);
    }

    let mut r = 1;
    for line in input.lines() {
        let line_bytes = line.as_bytes();
        unsafe {
            let row_start = r * padded_width + 1; // +1 for left padding
            let dst_ptr = buffer.as_mut_ptr().add(row_start);
            
            let mut i = 0;
            let len = line_bytes.len();
            while i + 32 <= len {
                let chunk = _mm256_loadu_si256(line_bytes.as_ptr().add(i) as *const __m256i);
                let mask = _mm256_cmpeq_epi8(chunk, v_at);
                let val = _mm256_and_si256(mask, v_one); // 0xFF & 1 = 1
                _mm256_storeu_si256(dst_ptr.add(i) as *mut __m256i, val);
                i += 32;
            }
            
            // tail
            for j in i..len {
                if line_bytes[j] == b'@' {
                    *dst_ptr.add(j) = 1;
                }
            }
        }
        r += 1;
    }
    
    Input {
        grid: &buffer[0..needed+64], // add padding slice
        width: padded_width,
        height: padded_height,
    }
}

fn parse<'a>(input: &str, buffer: &'a mut [u8]) -> Input<'a> {
    #[cfg(target_arch = "x86_64")]
    if is_x86_feature_detected!("avx2") {
        unsafe { return parse_avx2(input, buffer); }
    }
    
    let mut lines = input.lines().peekable();
    let first_line = lines.peek().unwrap_or(&"");
    let real_width = first_line.len();
    let real_height = input.lines().count();

    let width = real_width + 2; 
    let height = real_height + 2;
    
    let needed = width * height + 64;

    buffer[..needed].fill(0);

    for (r, line) in input.lines().enumerate() {
        for (c, char) in line.bytes().enumerate() {
            if char == b'@' {
                buffer[(r + 1) * width + (c + 1)] = 1;
            }
        }
    }

    Input {
        grid: &buffer[..needed],
        width,
        height,
    }
}

fn main() -> Result<()> {
    let input_data = get_input(2025, 4)?;
    
    let mut main_buffer = [0u8; MAX_GRID_SIZE];

    let parse_start = Instant::now();
    let input = parse(&input_data, &mut main_buffer);
    let _parse_time = parse_start.elapsed();

    println!("--- Day 4 ---");

    println!("Warming up...");
    for _ in 0..1000 {
        std::hint::black_box(part1(&input));
        std::hint::black_box(part2(&input));
    }

    const ITERATIONS: u32 = 10000;
    
    let mut bench_buffer = [0u8; MAX_GRID_SIZE];
    let start = Instant::now();
    for _ in 0..ITERATIONS {
        std::hint::black_box(parse(&input_data, &mut bench_buffer));
    }
    let parse_time_avg = start.elapsed();
    println!("Parse: Average: {:?}", parse_time_avg / ITERATIONS);
    
    let start = Instant::now();
    let mut p1_sum = 0;
    for _ in 0..ITERATIONS {
        p1_sum += part1(&input);
    }
    let p1_time = start.elapsed();
    println!("Part 1: {} (Average: {:?})", p1_sum / ITERATIONS as usize, p1_time / ITERATIONS);

    let start = Instant::now();
    let mut p2_sum = 0;
    for _ in 0..ITERATIONS {
        p2_sum += part2(&input);
    }
    let p2_time = start.elapsed();
    println!("Part 2: {} (Average: {:?})", p2_sum / ITERATIONS as usize, p2_time / ITERATIONS);

    println!("\nTimings (Total over {} runs):", ITERATIONS);
    println!("  Part 1 Total: {:?}", p1_time);
    println!("  Part 2 Total: {:?}", p2_time);
    
    Ok(())
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
#[allow(unused_unsafe)]
unsafe fn solve_part1_avx2(grid: &[u8], width: usize, height: usize) -> usize {
    unsafe {
        let mut total_count = 0;
        
        let w = width as isize;
        let offsets = [ 
            -w - 1, -w, -w + 1,
            -1,      1,
             w - 1,  w,  w + 1
        ];

        let v_one = _mm256_set1_epi8(1);
        let v_four = _mm256_set1_epi8(4);
        let v_zero = _mm256_setzero_si256();
        let mut acc = _mm256_setzero_si256();
        let mut iter_count = 0;

        for r in 1..height - 1 {
            let row_start = r * width;
            let mut c = 1;
            
            while c + 32 < width - 1 {
                let idx = row_start + c;
                let ptr = grid.as_ptr().add(idx);
                let center = _mm256_loadu_si256(ptr as *const __m256i);
                let is_active = _mm256_cmpeq_epi8(center, v_one);
                
                let n0 = _mm256_loadu_si256(ptr.offset(offsets[0]) as *const __m256i);
                let n1 = _mm256_loadu_si256(ptr.offset(offsets[1]) as *const __m256i);
                let n2 = _mm256_loadu_si256(ptr.offset(offsets[2]) as *const __m256i);
                let n3 = _mm256_loadu_si256(ptr.offset(offsets[3]) as *const __m256i);
                let n4 = _mm256_loadu_si256(ptr.offset(offsets[4]) as *const __m256i);
                let n5 = _mm256_loadu_si256(ptr.offset(offsets[5]) as *const __m256i);
                let n6 = _mm256_loadu_si256(ptr.offset(offsets[6]) as *const __m256i);
                let n7 = _mm256_loadu_si256(ptr.offset(offsets[7]) as *const __m256i);

                let sum1 = _mm256_add_epi8(n0, n1);
                let sum2 = _mm256_add_epi8(n2, n3);
                let sum3 = _mm256_add_epi8(n4, n5);
                let sum4 = _mm256_add_epi8(n6, n7);
                
                let total = _mm256_add_epi8(_mm256_add_epi8(sum1, sum2), _mm256_add_epi8(sum3, sum4));
                
                let is_accessible = _mm256_cmpgt_epi8(v_four, total);
                let result = _mm256_and_si256(is_active, is_accessible);
                acc = _mm256_sub_epi8(acc, result);
                
                iter_count += 1;
                if iter_count == 255 {
                    let sums = _mm256_sad_epu8(acc, v_zero);
                    let cast: [u64; 4] = std::mem::transmute(sums);
                    total_count += (cast[0] + cast[1] + cast[2] + cast[3]) as usize;
                    
                    acc = v_zero;
                    iter_count = 0;
                }

                c += 32;
            }

            for x in (row_start + c)..(row_start + width - 1) {
                 if grid[x] == 1 {
                    let mut s = 0;
                    for &off in &offsets { s += grid[(x as isize + off) as usize]; }
                    if s < 4 { total_count += 1; }
                }
            }
        }
        
        let sums = _mm256_sad_epu8(acc, v_zero);
        let cast: [u64; 4] = std::mem::transmute(sums);
        total_count += (cast[0] + cast[1] + cast[2] + cast[3]) as usize;
        
        total_count
    }
}

fn part1(input: &Input) -> usize {
    #[cfg(target_arch = "x86_64")]
    if is_x86_feature_detected!("avx2") {
        return unsafe { solve_part1_avx2(&input.grid, input.width, input.height) };
    }
    0
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
#[allow(unused_unsafe)]
unsafe fn solve_part2_avx2(grid_in: &[u8], width: usize, height: usize) -> usize {
    unsafe {
        let w = width as isize;
    let offsets = [ 
        -w - 1, -w, -w + 1,
        -1,      1,
         w - 1,  w,  w + 1
    ];
    
    const MAX_SIZE: usize = 32768; 
    let mut state_buf = MaybeUninit::<[u8; MAX_SIZE]>::uninit();
    let mut queue_buf = MaybeUninit::<[u16; MAX_SIZE]>::uninit(); 
    
    let state_ptr = state_buf.as_mut_ptr() as *mut u8;
    let queue_base = queue_buf.as_mut_ptr() as *mut u16;
    
    std::ptr::write_bytes(state_ptr, 0, MAX_SIZE);
    
    let mut q_head = queue_base;
    
    let v_one = _mm256_set1_epi8(1);
    let v_eight = _mm256_set1_epi8(8); 
    
    for r in 1..height - 1 {
        let row_start = r * width;
        let mut c = 1;
        while c + 32 < width - 1 {
            let idx = row_start + c;
            let ptr = grid_in.as_ptr().add(idx);
            
            let center_active = _mm256_loadu_si256(ptr as *const __m256i); 

            let n0 = _mm256_loadu_si256(ptr.offset(offsets[0]) as *const __m256i);
            let n1 = _mm256_loadu_si256(ptr.offset(offsets[1]) as *const __m256i);
            let n2 = _mm256_loadu_si256(ptr.offset(offsets[2]) as *const __m256i);
            let n3 = _mm256_loadu_si256(ptr.offset(offsets[3]) as *const __m256i);
            let n4 = _mm256_loadu_si256(ptr.offset(offsets[4]) as *const __m256i);
            let n5 = _mm256_loadu_si256(ptr.offset(offsets[5]) as *const __m256i);
            let n6 = _mm256_loadu_si256(ptr.offset(offsets[6]) as *const __m256i);
            let n7 = _mm256_loadu_si256(ptr.offset(offsets[7]) as *const __m256i);

            let sum1 = _mm256_add_epi8(n0, n1);
            let sum2 = _mm256_add_epi8(n2, n3);
            let sum3 = _mm256_add_epi8(n4, n5);
            let sum4 = _mm256_add_epi8(n6, n7);
            let total = _mm256_add_epi8(_mm256_add_epi8(sum1, sum2), _mm256_add_epi8(sum3, sum4));
            
            let total_shl1 = _mm256_add_epi8(total, total);
            let val = _mm256_or_si256(total_shl1, center_active);
            
            _mm256_storeu_si256(state_ptr.add(idx) as *mut __m256i, val);
            
            let is_small_enough = _mm256_cmpgt_epi8(v_eight, val); 
            let is_active_mask = _mm256_cmpeq_epi8(_mm256_and_si256(val, v_one), v_one);
            let to_queue_mask = _mm256_and_si256(is_small_enough, is_active_mask);
            
            let mut mask = _mm256_movemask_epi8(to_queue_mask);
            while mask != 0 {
                let tz = mask.trailing_zeros();
                *q_head = (idx as u32 + tz) as u16;
                q_head = q_head.add(1);
                
                mask &= !(1 << tz);
            }
            c += 32;
        }
        
        for x in (row_start + c)..(row_start + width - 1) {
            if grid_in[x] == 1 {
                let mut n_sum = 0;
                for &off in &offsets { n_sum += grid_in[(x as isize + off) as usize]; }
                let v = (n_sum << 1) | 1;
                *state_ptr.add(x) = v;
                if n_sum < 4 {
                    *q_head = x as u16;
                    q_head = q_head.add(1);
                }
            }
        }
    }
    let mut total_removed = 0;
    
    // macro for single neighbor update
    macro_rules! update_neighbor {
        ($ni:expr, $q_head:ident, $state_ptr:ident) => {
            let ptr = $state_ptr.add($ni);
            let v = *ptr;
            if (v & 1) != 0 {
                let nv = v - 2;
                *ptr = nv;
                *$q_head = $ni as u16;
                $q_head = $q_head.add((nv == 7) as usize);
            }
        }
    }

    // 2-way Loop
    while q_head.offset_from(queue_base) >= 2 {
        q_head = q_head.sub(2);
        
        // prefetch (depth 4 lookahead to current head)
        if q_head.offset_from(queue_base) >= 2 {
             let p1 = *q_head.sub(1) as usize;
             let p2 = *q_head.sub(2) as usize;
             _mm_prefetch(state_ptr.add(p1) as *const i8, _MM_HINT_T0);
             _mm_prefetch(state_ptr.add(p2) as *const i8, _MM_HINT_T0);
        }

        let idx1 = *q_head.add(1) as usize;
        let idx2 = *q_head as usize;     
        
        // process idx1
        {
            let idx = idx1;
            let s_ptr = state_ptr.add(idx);
            let s_val = *s_ptr;
            if (s_val & 1) != 0 {
                *s_ptr = 0; 
                total_removed += 1;
                
                let idx_isize = idx as isize;
                update_neighbor!((idx_isize + offsets[0]) as usize, q_head, state_ptr);
                update_neighbor!((idx_isize + offsets[1]) as usize, q_head, state_ptr);
                update_neighbor!((idx_isize + offsets[2]) as usize, q_head, state_ptr);
                update_neighbor!((idx_isize + offsets[3]) as usize, q_head, state_ptr);
                update_neighbor!((idx_isize + offsets[4]) as usize, q_head, state_ptr);
                update_neighbor!((idx_isize + offsets[5]) as usize, q_head, state_ptr);
                update_neighbor!((idx_isize + offsets[6]) as usize, q_head, state_ptr);
                update_neighbor!((idx_isize + offsets[7]) as usize, q_head, state_ptr);
            }
        }
        
        // process idx2
        {
            let idx = idx2;
            let s_ptr = state_ptr.add(idx);
            let s_val = *s_ptr;
            if (s_val & 1) != 0 {
                *s_ptr = 0; 
                total_removed += 1;
                
                let idx_isize = idx as isize;
                update_neighbor!((idx_isize + offsets[0]) as usize, q_head, state_ptr);
                update_neighbor!((idx_isize + offsets[1]) as usize, q_head, state_ptr);
                update_neighbor!((idx_isize + offsets[2]) as usize, q_head, state_ptr);
                update_neighbor!((idx_isize + offsets[3]) as usize, q_head, state_ptr);
                update_neighbor!((idx_isize + offsets[4]) as usize, q_head, state_ptr);
                update_neighbor!((idx_isize + offsets[5]) as usize, q_head, state_ptr);
                update_neighbor!((idx_isize + offsets[6]) as usize, q_head, state_ptr);
                update_neighbor!((idx_isize + offsets[7]) as usize, q_head, state_ptr);
            }
        }
    }
    
    // tail loop (scalar)
    while q_head > queue_base {
        q_head = q_head.sub(1);
        let idx = *q_head as usize; 
        
        // prefetch (Depth 1)
        
        let s_ptr = state_ptr.add(idx);
        let s_val = *s_ptr;
        if (s_val & 1) == 0 { continue; }
        
        *s_ptr = 0; 
        total_removed += 1;
        
        let idx_isize = idx as isize;
        update_neighbor!((idx_isize + offsets[0]) as usize, q_head, state_ptr);
        update_neighbor!((idx_isize + offsets[1]) as usize, q_head, state_ptr);
        update_neighbor!((idx_isize + offsets[2]) as usize, q_head, state_ptr);
        update_neighbor!((idx_isize + offsets[3]) as usize, q_head, state_ptr);
        update_neighbor!((idx_isize + offsets[4]) as usize, q_head, state_ptr);
        update_neighbor!((idx_isize + offsets[5]) as usize, q_head, state_ptr);
        update_neighbor!((idx_isize + offsets[6]) as usize, q_head, state_ptr);
        update_neighbor!((idx_isize + offsets[7]) as usize, q_head, state_ptr);
    }
    
    total_removed
    }
}



fn part2(input: &Input) -> usize {
    #[cfg(target_arch = "x86_64")]
    if is_x86_feature_detected!("avx2") {
        unsafe { return solve_part2_avx2(&input.grid, input.width, input.height); }
    }
    0
}