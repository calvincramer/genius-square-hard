use rayon::prelude::*;
use std::time::{SystemTime, UNIX_EPOCH};

const DICE: [[&str; 6]; 7] = [
    ["A6", "A6", "A6", "F1", "F1", "F1"],
    ["D5", "F4", "E4", "F5", "E6", "E5"],
    ["B1", "B2", "B3", "A2", "A3", "C2"],
    ["B6", "F2", "A5", "F2", "E1", "A5"],
    ["C4", "E3", "D3", "D4", "B4", "C3"],
    ["C1", "A1", "F3", "D2", "E2", "D1"],
    ["C6", "A4", "D6", "C5", "B5", "F6"],
];

const PIECES: [&[(i32, i32)]; 9] = [
    &[(0, 0)],
    &[(0, 0), (0, 1)],
    &[(0, 0), (0, 1), (0, 2)],
    &[(0, 0), (0, 1), (0, 2), (0, 3)],
    &[(0, 0), (0, 1), (1, 0), (1, 1)],
    &[(0, 0), (0, 1), (1, 0)],
    &[(0, 0), (0, 1), (0, 2), (1, 2)],
    &[(0, 1), (1, 0), (1, 1), (1, 2)],
    &[(0, 1), (1, 0), (1, 1), (2, 0)],
];
const COLORS: [u8; 9] = [33, 180, 208, 94, 34, 129, 117, 226, 196];

type Solution = [u64; 9];

fn cell(s: &str) -> Option<usize> {
    let b = s.trim().to_ascii_uppercase().into_bytes();
    match b[..] {
        [r @ b'A'..=b'F', c @ b'1'..=b'6'] => Some((r - b'A') as usize * 6 + (c - b'1') as usize),
        _ => None,
    }
}

fn orientations(shape: &[(i32, i32)]) -> Vec<Vec<(i32, i32)>> {
    let mut out: Vec<Vec<(i32, i32)>> = vec![];
    let mut cur = shape.to_vec();
    for flip in 0..2 {
        for _ in 0..4 {
            cur = cur.iter().map(|&(r, c)| (c, -r)).collect();
            let mr = cur.iter().map(|p| p.0).min().unwrap();
            let mut n: Vec<_> = cur.iter().map(|&(r, c)| (r - mr, c)).collect();
            n.sort();
            let (ar, ac) = n[0];
            n = n.iter().map(|&(r, c)| (r - ar, c - ac)).collect();
            if !out.contains(&n) {
                out.push(n);
            }
        }
        if flip == 0 {
            cur = cur.iter().map(|&(r, c)| (r, -c)).collect();
        }
    }
    out
}

/// placements[cell] = (piece, mask) pairs whose first cell (row-major) is `cell`
fn placements() -> Vec<Vec<(usize, u64)>> {
    let mut t = vec![vec![]; 36];
    for (p, shape) in PIECES.iter().enumerate() {
        for o in orientations(shape) {
            for a in 0..36i32 {
                let (ar, ac) = (a / 6, a % 6);
                let cells: Vec<_> = o.iter().map(|&(r, c)| (ar + r, ac + c)).collect();
                if cells
                    .iter()
                    .all(|&(r, c)| (0..6).contains(&r) && (0..6).contains(&c))
                {
                    let m = cells.iter().fold(0u64, |m, &(r, c)| m | 1 << (r * 6 + c));
                    t[a as usize].push((p, m));
                }
            }
        }
    }
    t
}

struct Search<'a> {
    pl: &'a [Vec<(usize, u64)>],
    cur: Solution,
    count: u64,
    first: Option<Solution>,
    limit: u64,
}

impl Search<'_> {
    fn dfs(&mut self, occ: u64, used: u16) {
        if used == 0x1ff {
            self.count += 1;
            self.first.get_or_insert(self.cur);
            return;
        }
        let a = (!occ).trailing_zeros() as usize;
        let pl = self.pl;
        for &(p, m) in &pl[a] {
            if used >> p & 1 == 0 && m & occ == 0 {
                self.cur[p] = m;
                self.dfs(occ | m, used | 1 << p);
                if self.count >= self.limit {
                    return;
                }
            }
        }
    }
}

fn solve(pl: &[Vec<(usize, u64)>], dots: u64, limit: u64) -> (u64, Option<Solution>) {
    let mut s = Search {
        pl,
        cur: [0; 9],
        count: 0,
        first: None,
        limit,
    };
    s.dfs(dots, 0);
    (s.count, s.first)
}

fn render(dots: u64, sol: Option<&Solution>) -> String {
    let mut s = String::new();
    s += "  1 2 3 4 5 6\n";
    for r in 0..6 {
        s.push((b'A' + r as u8) as char);
        for c in 0..6 {
            let bit = 1u64 << (r * 6 + c);
            if dots & bit != 0 {
                s += " \x1b[38;2;222;184;135m●\x1b[0m";
            } else if let Some(p) = sol.and_then(|x| x.iter().position(|m| m & bit != 0)) {
                s += &format!(" \x1b[38;5;{}m■\x1b[0m", COLORS[p]);
            } else {
                s += " ·";
            }
        }
        s.push('\n');
    }
    s
}

fn splitmix(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9e3779b97f4a7c15);
    x = (x ^ x >> 30).wrapping_mul(0xbf58476d1ce4e5b9);
    x = (x ^ x >> 27).wrapping_mul(0x94d049bb133111eb);
    x ^ x >> 31
}

fn roll(seed: u64) -> u64 {
    DICE.iter().enumerate().fold(0, |m, (i, d)| {
        m | 1 << cell(d[(splitmix(seed ^ splitmix(i as u64)) % 6) as usize]).unwrap()
    })
}

fn roll_random(seed: u64) -> u64 {
    let (mut m, mut k) = (0u64, 0u64);
    while m.count_ones() < 7 {
        k += 1;
        m |= 1 << (splitmix(seed ^ splitmix(k)) % 36);
    }
    m
}

fn main() {
    let (mut threshold, mut show, mut dice) = (10u64, false, false);
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        let mut val = || args.next().unwrap_or_else(|| panic!("{a} needs a value"));
        match a.as_str() {
            "-t" | "--threshold" => threshold = val().parse().expect("bad threshold"),
            "-s" | "--solution" => show = true,
            "-d" | "--dice" => dice = true,
            _ => {
                eprintln!(
                    "usage: genius-square-hard [options]

Randomly places 7 dots on the 6x6 board forever and prints the configurations that have less than
a certain number of solutions. Stop with ctrl-c.

  -t, --threshold N  Print only configurations with at least 1 and at most N
                     solutions. The default is 10.
  -s, --solution     Also print a solution
  -d, --dice         Place dots using the real game dice. This limits
                     configurations. The default is to place the dots randomly"
                );
                std::process::exit(1);
            }
        }
    }
    let pl = placements();
    let seed = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos() as u64;
    (0..u64::MAX).into_par_iter().for_each(|i| {
        let s = seed.wrapping_add(i);
        let dots = if dice { roll(s) } else { roll_random(s) };
        let (n, first) = solve(&pl, dots, threshold + 1);
        if n > 0 && n <= threshold {
            let names: Vec<_> = (0..36)
                .filter(|b| dots >> b & 1 == 1)
                .map(|b| format!("{}{}", (b'A' + b as u8 / 6) as char, b % 6 + 1))
                .collect();
            println!(
                "{n} solutions - {}\n{}",
                names.join(" "),
                render(dots, if show { first.as_ref() } else { None })
            );
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn orientation_counts() {
        let c: Vec<_> = PIECES.iter().map(|p| orientations(p).len()).collect();
        assert_eq!(c, [1, 2, 2, 2, 1, 4, 8, 4, 4]);
    }

    #[test]
    fn solutions_tile_board() {
        let pl = placements();
        for seed in 0..200 {
            let dots = roll(seed);
            assert_eq!(dots.count_ones(), 7);
            let (n, first) = solve(&pl, dots, u64::MAX);
            assert_eq!(n > 0, first.is_some());
            if let Some(s) = first {
                for (p, m) in s.iter().enumerate() {
                    assert_eq!(m.count_ones() as usize, PIECES[p].len());
                }
                let all = s.iter().fold(0, |a, m| {
                    assert_eq!(a & m, 0);
                    a | m
                });
                assert_eq!(all | dots, (1 << 36) - 1);
                assert_eq!(all & dots, 0);
            }
        }
    }
}
