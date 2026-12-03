#[aoc(day3, part1)]
fn part1(input: &[&str]) -> u32 {
    let n = input.len();
    assert_eq!(input[0].len(), n);

    let grid: Vec<&[u8]> = input.iter().map(|row| row.as_bytes()).collect();
    let mut count = 0;

    for i in 0..n {
        for j in 0..n {
            if grid[i][j] == b'#' {
                for k in (j + 1)..n {
                    if grid[i][k] == b'#' {
                        let side_len = k - j;
                        if i + side_len < n
                            && grid[i + side_len][j] == b'#'
                            && grid[i + side_len][k] == b'#'
                        {
                            count += 1;
                        }
                    }
                }
            }
        }
    }

    return count;
}

#[aoc(day3, part1, sparse)]
fn part1_sparse(input: &[&str]) -> u32 {
    let n = input.len();
    assert_eq!(input[0].len(), n);

    let grid: Vec<&[u8]> = input.iter().map(|row| row.as_bytes()).collect();
    let rows: Vec<Vec<usize>> = grid
        .iter()
        .map(|row| {
            row.iter()
                .enumerate()
                .filter_map(|(c, &b)| (b == b'#').then_some(c))
                .collect()
        })
        .collect();

    let mut count = 0;

    for (i, cols) in rows.iter().enumerate() {
        for (idx1, &c1) in cols.iter().enumerate() {
            for &c2 in &cols[idx1 + 1..] {
                let side_len = c2 - c1;
                if i + side_len >= n {
                    break;
                }
                if grid[i + side_len][c1] == b'#' && grid[i + side_len][c2] == b'#' {
                    count += 1;
                }
            }
        }
    }

    return count;
}

#[aoc(day3, part2)]
fn part2(input: &[&str]) -> u32 {
    let n = input.len();
    assert_eq!(input[0].len(), n);

    let grid: Vec<&[u8]> = input.iter().map(|row| row.as_bytes()).collect();
    let mut count = 0;

    for i in 0..n {
        for j in 0..n {
            if grid[i][j] == b'#' {
                for k in i..n {
                    // O(n^4), we hate to see those.
                    for l in (j + 1)..n {
                        if grid[k][l] == b'#' {
                            let di = k - i;
                            let dj = l - j;
                            if j >= di
                                && k + dj < n
                                && grid[k + dj][l - di] == b'#'
                                && grid[i + dj][j - di] == b'#'
                            {
                                count += 1;
                            }
                        }
                    }
                }
            }
        }
    }

    return count;
}

// I feel like there's some way to do better on a sparse grid, but could not figure out how...
// #[aoc(day3, part2, sparse)]
// fn part2_sparse(input: &[&str]) -> u32 {}
