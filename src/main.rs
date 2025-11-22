use std::{cmp::min, fs::read, path::PathBuf};

use clap::Parser;
use pa_types::{Cigar, CigarOp};

type S<'a> = &'a [u8];

fn nw(a: S, b: S) -> Cigar {
    let n = a.len();
    let m = b.len();
    let mut dp = vec![vec![0; m + 1]; n + 1];
    for i in 0..=n {
        dp[i][0] = i as i32;
    }
    for j in 0..=m {
        dp[0][j] = j as i32;
    }
    for i in 1..=n {
        for j in 1..=m {
            if a[i - 1] == b[j - 1] {
                // match
                dp[i][j] = dp[i - 1][j - 1];
            } else {
                // indel
                dp[i][j] = min(
                    dp[i - 1][j] + 1, // Deletion
                    dp[i][j - 1] + 1, // Insertion
                );
            }
        }
    }

    // trace
    let mut cigar = Cigar::default();
    let mut i = n;
    let mut j = m;
    while i > 0 || j > 0 {
        let mut change = false;
        // match
        while i > 0 && j > 0 && a[i - 1] == b[j - 1] {
            change = true;
            assert!(dp[i][j] == dp[i - 1][j - 1]);
            cigar.push(CigarOp::Match);
            i -= 1;
            j -= 1;
        }
        // insert
        while j > 0 && dp[i][j] == dp[i][j - 1] + 1 {
            change = true;
            cigar.push(CigarOp::Ins);
            j -= 1;
        }
        // delete
        while i > 0 && dp[i][j] == dp[i - 1][j] + 1 {
            change = true;
            cigar.push(CigarOp::Del);
            i -= 1;
        }
        assert!(change);
    }
    cigar.reverse();
    cigar
}

fn merge(base: S, l: S, r: S) -> Vec<u8> {
    let c1 = nw(base, l);
    let c2 = nw(base, r);
    // eprintln!("left diff: {:?}", c1);
    // eprintln!("right diff: {:?}", c2);
    // merge the cigars.

    let mut merged = l.to_vec();
    let mut inserted = 0;

    // We have the positions in b where we want to insert. We translate those to positions in a via c1.
    let path = c1.to_path();
    let mut i = 0;

    let mut pbr = 0; // pos in base
    let mut pr = 0; // pos in right
    for op in c2.ops {
        let cnt = op.cnt as usize;
        match op.op {
            CigarOp::Ins => {
                let insert = &r[pr..pr + cnt];
                pr += cnt;

                // Now walk l until the corresponding position in base is reached.
                while i < path.len() && (path[i].0 as usize) < pbr {
                    i += 1;
                }
                // Insert at position j in left.
                // or j+inserted in `merged`.
                let j = path[i].1 as usize + inserted;
                merged.splice(j..j, insert.iter().cloned());
                inserted += cnt;
            }
            CigarOp::Del => {
                // Now walk l until the corresponding position in base is reached.
                while i < path.len() && (path[i].0 as usize) < pbr {
                    i += 1;
                }
                pbr += cnt;

                // Delete at position j from left.
                // or j+inserted in `merged`.
                let j = path[i].1 as usize + inserted;
                merged.drain(j..j + cnt);
                inserted -= cnt;
            }
            CigarOp::Match => {
                pr += cnt;
                pbr += cnt;
            }
            _ => panic!(),
        }
    }

    merged
}

#[derive(clap::Parser)]
struct Args {
    base: PathBuf,
    left: PathBuf,
    right: PathBuf,
}

fn main() {
    let args = Args::parse();

    let base = read(&args.base).unwrap();
    let left = read(&args.left).unwrap();
    let right = read(&args.right).unwrap();

    // println!("<<<<<<< LEFT");
    // print!("{}", String::from_utf8_lossy(&left));
    // println!("||||||| BASE");
    // print!("{}", String::from_utf8_lossy(&base));
    // println!("=======");
    // print!("{}", String::from_utf8_lossy(&right));
    // println!(">>>>>>> RIGHT");

    let merged = merge(&base, &left, &right);

    // println!();
    // println!("=> MERGED");
    print!("{}", String::from_utf8_lossy(&merged));
}
