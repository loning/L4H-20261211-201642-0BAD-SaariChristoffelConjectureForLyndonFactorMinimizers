// Closure certificate: every Lyndon word w with |w| >= 2 is uv with u, v Lyndon,
// u < v (standard factorization), and L(uv) >= max(L(u), L(v)) + 1. Hence all
// Lyndon words over `sigma` letters with L <= kmax and length <= nmax are found
// by kmax rounds of pairwise concatenation starting from the letters.
// Prints, per length, the minimum L among found words (or "none": every Lyndon
// word of that length has L > kmax).
use std::collections::HashSet;
use std::env;
fn is_lyndon(w: &[u8]) -> bool {
  // Duval: w is Lyndon iff the scan from 0 never meets a larger earlier letter
  // and the final period equals |w|.
  let n = w.len(); if n == 0 { return false; }
  let (mut k, mut p) = (0usize, 1usize);
  for j in 1..n { if w[k] < w[j] { k = 0; p = j + 1; } else if w[k] == w[j] { k += 1; } else { return false; } }
  p == n
}
fn lcount(w: &[u8], buf: &mut Vec<(u8, u128)>) -> usize {
  buf.clear(); let n = w.len();
  for i in 0..n { let mut k = i; let mut key: u128 = w[i] as u128; buf.push((1, key));
    for j in i + 1..n { key = key * 16 + w[j] as u128;
      if w[k] < w[j] { k = i; buf.push(((j - i + 1) as u8, key)); } else if w[k] == w[j] { k += 1; } else { break; } } }
  buf.sort_unstable(); buf.dedup(); buf.len()
}
fn naive_is_lyndon(w: &[u8]) -> bool { if w.is_empty() { return false; } (1..w.len()).all(|i| { let mut r = w[i..].to_vec(); r.extend_from_slice(&w[..i]); w < r.as_slice() }) }
fn naive_lcount(w: &[u8]) -> usize { let mut s = HashSet::new(); for i in 0..w.len() { for j in i + 1..=w.len() { if naive_is_lyndon(&w[i..j]) { s.insert(w[i..j].to_vec()); } } } s.len() }
fn main() {
  let a: Vec<String> = env::args().collect();
  let sigma: u8 = a[1].parse().unwrap(); let kmax: usize = a[2].parse().unwrap(); let nmax: usize = a[3].parse().unwrap();
  assert!(sigma <= 16 && nmax <= 32);
  let mut buf = Vec::new();
  // self-test of the fast routines against the naive definitions on all words up to length 7 over 3 letters
  for len in 1..=7usize { let tot = 3usize.pow(len as u32); for c in 0..tot { let mut x = c; let w: Vec<u8> = (0..len).map(|_| { let d = (x % 3) as u8; x /= 3; d }).collect();
    assert_eq!(is_lyndon(&w), naive_is_lyndon(&w)); assert_eq!(lcount(&w, &mut buf), naive_lcount(&w)); } }
  let mut all: Vec<(Vec<u8>, usize)> = (0..sigma).map(|c| (vec![c], 1)).collect();
  let mut seen: HashSet<Vec<u8>> = all.iter().map(|x| x.0.clone()).collect();
  let mut pairs_tested: u64 = 0;
  for k in 2..=kmax {
    let cur = all.clone(); let mut add = vec![];
    for (u, lu) in &cur { if *lu >= k { continue; } for (v, lv) in &cur {
      if *lv >= k || u >= v || u.len() + v.len() > nmax { continue; }
      pairs_tested += 1;
      let mut w = u.clone(); w.extend_from_slice(v);
      if seen.contains(&w) || !is_lyndon(&w) { continue; }
      let l = lcount(&w, &mut buf); if l <= k { seen.insert(w.clone()); add.push((w, l)); } } }
    all.extend(add); eprintln!("k={} size={} maxlen={} pairs_tested={}", k, all.len(), all.iter().map(|x| x.0.len()).max().unwrap(), pairs_tested);
  }
  // optional top-down check: every Lyndon uv with u, v found (L <= kmax) and |u|+|v| = top
  if a.len() > 4 { let top: usize = a[4].parse().unwrap(); let mut cnt = 0u64; let mut lyn = 0u64; let mut minl = usize::MAX;
    for (u, _) in &all { for (v, _) in &all { if u.len() + v.len() != top || u >= v { continue; } cnt += 1;
      let mut w = u.clone(); w.extend_from_slice(v); if !is_lyndon(&w) { continue; } lyn += 1; let l = lcount(&w, &mut buf); if l < minl { minl = l; } } }
    println!("top-down sigma={} kmax={} length={} pairs={} lyndon_pairs={} min_L={}", sigma, kmax, top, cnt, lyn, minl); }
  for n in 1..=nmax { let m = all.iter().filter(|x| x.0.len() == n).map(|x| x.1).min();
    match m { None => println!("sigma={} n={} none (every Lyndon word has L > {})", sigma, n, kmax), Some(m) => println!("sigma={} n={} min={}", sigma, n, m) } }
}
