// Brute force over ALL Lyndon words of length n on k letters (FKM generation):
// minimum number of distinct Lyndon factors, number of minimizers, and the
// minimizers that are not lower Christoffel words (two letters a<b,
// w_i = b iff floor((i+1)p/n) - floor(ip/n) = 1, gcd(p,n)=1, 0<p<n).
use std::env;
fn lyndon_factors(w: &[u8], buf: &mut Vec<(u8, u128)>) -> usize {
  // distinct Lyndon factors; a prefix u[0..l] of u = w[i..] is Lyndon iff
  // Duval's scan reports a strict increase at step l (period == length).
  buf.clear();
  let n = w.len();
  for i in 0..n {
    let mut k = i; // compare position
    // l = 1 is always Lyndon
    let mut key: u128 = w[i] as u128; buf.push((1, key));
    let mut j = i + 1;
    while j < n {
      key = key * 16 + w[j] as u128; // k <= 16 letters
      if w[k] < w[j] { k = i; buf.push(((j - i + 1) as u8, key)); }
      else if w[k] == w[j] { k += 1; }
      else { break; }
      j += 1;
    }
  }
  buf.sort_unstable(); buf.dedup(); buf.len()
}
fn christoffel(w: &[u8]) -> bool {
  let n = w.len(); if n == 1 { return true; }
  let mut l: Vec<u8> = w.to_vec(); l.sort(); l.dedup(); if l.len() != 2 { return false; }
  let (a, b) = (l[0], l[1]);
  (1..n).filter(|&p| gcd(p, n) == 1).any(|p| (0..n).all(|i| w[i] == if (i + 1) * p / n - i * p / n == 1 { b } else { a }))
}
fn gcd(a: usize, b: usize) -> usize { if b == 0 { a } else { gcd(b, a % b) } }
fn main() {
  let a: Vec<String> = env::args().collect();
  let k: u8 = a[1].parse().unwrap(); let n: usize = a[2].parse().unwrap();
  // FKM: generate Lyndon words of length exactly n
  let mut buf = Vec::new();
  let mut best = usize::MAX; let mut nbest = 0u64; let mut total = 0u64; let mut mins: Vec<Vec<u8>> = vec![];
  let mut arr = vec![0u8; n + 1];
  fn gen(t: usize, p: usize, n: usize, k: u8, arr: &mut Vec<u8>, f: &mut dyn FnMut(&[u8])) {
    if t > n { if p == n { f(&arr[1..=n]); } return; }
    arr[t] = arr[t - p]; gen(t + 1, p, n, k, arr, f);
    for c in arr[t - p] + 1..k { arr[t] = c; gen(t + 1, t, n, k, arr, f); }
  }
  let mut f = |x: &[u8]| {
    total += 1;
    let c = lyndon_factors(x, &mut buf);
    if c < best { best = c; nbest = 0; mins.clear(); }
    if c == best { nbest += 1; if !christoffel(x) && mins.len() < 20 { mins.push(x.to_vec()); } }
  };
  arr[0] = 0; gen(1, 1, n, k, &mut arr, &mut f);
  let nc: Vec<String> = mins.iter().map(|m| m.iter().map(|c| (b'0' + c) as char).collect()).collect();
  println!("k={} n={} lyndon_words={} min={} minimizers={} nonchristoffel={:?}", k, n, total, best, nbest, nc);
}
