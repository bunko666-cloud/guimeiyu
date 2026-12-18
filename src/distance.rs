use std::collections::{HashMap, HashSet};

pub fn levenshtein(a: &str, b: &str, max_dist: Option<i32>) -> i32 {
    let ac: Vec<char> = a.chars().collect();
    let bc: Vec<char> = b.chars().collect();
    let (s, t) = if ac.len() <= bc.len() { (&ac, &bc) } else { (&bc, &ac) };
    let m = s.len();
    let n = t.len();

    if let Some(lim) = max_dist {
        if lim < 0 {
            return -1;
        }
        if (n - m) as i32 > lim {
            return -1;
        }
    }
    if m == 0 {
        return n as i32;
    }

    let mut prev: Vec<usize> = (0..=m).collect();
    let mut curr: Vec<usize> = vec![0; m + 1];

    for j in 1..=n {
        curr[0] = j;
        let mut row_min = curr[0];
        let tj = t[j - 1];
        for i in 1..=m {
            let cost = usize::from(s[i - 1] != tj);
            let del = prev[i] + 1;
            let ins = curr[i - 1] + 1;
            let sub = prev[i - 1] + cost;
            let v = del.min(ins).min(sub);
            curr[i] = v;
            if v < row_min {
                row_min = v;
            }
        }
        if let Some(lim) = max_dist {
            if row_min as i32 > lim {
                return -1;
            }
        }
        std::mem::swap(&mut prev, &mut curr);
    }

    let ans = prev[m] as i32;
    if let Some(lim) = max_dist {
        if ans > lim {
            return -1;
        }
    }
    ans
}

/// True Optimal String Alignment / Damerau-Levenshtein distance with adjacent transpositions.
pub fn damerau_levenshtein(a: &str, b: &str) -> i32 {
    let s: Vec<char> = a.chars().collect();
    let t: Vec<char> = b.chars().collect();
    let m = s.len();
    let n = t.len();
    if m == 0 {
        return n as i32;
    }
    if n == 0 {
        return m as i32;
    }

    let max_d = m + n;
    let width = n + 2;
    let mut d = vec![0usize; (m + 2) * width];
    d[0] = max_d;
    for i in 0..=m {
        d[(i + 1) * width] = max_d;
        d[(i + 1) * width + 1] = i;
    }
    for j in 0..=n {
        d[j + 1] = max_d;
        d[width + j + 1] = j;
    }

    let mut da: HashMap<char, usize> = HashMap::new();
    for i in 1..=m {
        let mut db = 0usize;
        for j in 1..=n {
            let i1 = *da.get(&t[j - 1]).unwrap_or(&0);
            let j1 = db;
            let cost = if s[i - 1] == t[j - 1] {
                db = j;
                0
            } else {
                1
            };
            let sub = d[i * width + j] + cost;
            let ins = d[(i + 1) * width + j] + 1;
            let del = d[i * width + j + 1] + 1;
            let trans = d[i1 * width + j1] + (i - i1 - 1) + 1 + (j - j1 - 1);
            d[(i + 1) * width + j + 1] = sub.min(ins).min(del).min(trans);
        }
        da.insert(s[i - 1], i);
    }
    d[(m + 1) * width + n + 1] as i32
}

pub fn levenshtein_sim(a: &str, b: &str) -> f64 {
    let la = a.chars().count();
    let lb = b.chars().count();
    let max_len = la.max(lb);
    if max_len == 0 {
        return 1.0;
    }
    let dist = levenshtein(a, b, None) as f64;
    (1.0 - dist / max_len as f64).clamp(0.0, 1.0)
}

pub fn jaro(a: &str, b: &str) -> f64 {
    let s: Vec<char> = a.chars().collect();
    let t: Vec<char> = b.chars().collect();
    let m = s.len();
    let n = t.len();
    if m == 0 && n == 0 {
        return 1.0;
    }
    if m == 0 || n == 0 {
        return 0.0;
    }

    let match_dist = (m.max(n) / 2).saturating_sub(1);
    let mut s_matches = vec![false; m];
    let mut t_matches = vec![false; n];
    let mut matches = 0usize;

    for i in 0..m {
        let start = i.saturating_sub(match_dist);
        let end = (i + match_dist + 1).min(n);
        for j in start..end {
            if !t_matches[j] && s[i] == t[j] {
                s_matches[i] = true;
                t_matches[j] = true;
                matches += 1;
                break;
            }
        }
    }
    if matches == 0 {
        return 0.0;
    }

    let mut transpositions = 0usize;
    let mut k = 0usize;
    for i in 0..m {
        if !s_matches[i] {
            continue;
        }
        while !t_matches[k] {
            k += 1;
        }
        if s[i] != t[k] {
            transpositions += 1;
        }
        k += 1;
    }

    let mf = matches as f64;
    ((mf / m as f64) + (mf / n as f64) + ((mf - transpositions as f64 / 2.0) / mf)) / 3.0
}

pub fn jaro_winkler(a: &str, b: &str, prefix_scale: f64) -> f64 {
    let j = jaro(a, b);
    let p = prefix_scale.clamp(0.0, 0.25);
    let prefix_len = a
        .chars()
        .zip(b.chars())
        .take(4)
        .take_while(|(ca, cb)| ca == cb)
        .count();
    (j + (prefix_len as f64) * p * (1.0 - j)).clamp(0.0, 1.0)
}

fn char_ngrams(s: &str, n: usize) -> HashSet<Vec<char>> {
    let chars: Vec<char> = s.chars().collect();
    let mut set = HashSet::new();
    if chars.is_empty() || n == 0 {
        return set;
    }
    if chars.len() < n {
        set.insert(chars);
        return set;
    }
    for w in chars.windows(n) {
        set.insert(w.to_vec());
    }
    set
}

pub fn ngram_jaccard(a: &str, b: &str, n: i32) -> f64 {
    let k = n.max(1) as usize;
    let sa = char_ngrams(a, k);
    let sb = char_ngrams(b, k);
    if sa.is_empty() && sb.is_empty() {
        return 1.0;
    }
    let inter = sa.intersection(&sb).count() as f64;
    let union = sa.union(&sb).count() as f64;
    if union == 0.0 { 0.0 } else { inter / union }
}

pub fn ngram_dice(a: &str, b: &str, n: i32) -> f64 {
    let k = n.max(1) as usize;
    let sa = char_ngrams(a, k);
    let sb = char_ngrams(b, k);
    if sa.is_empty() && sb.is_empty() {
        return 1.0;
    }
    let denom = (sa.len() + sb.len()) as f64;
    if denom == 0.0 {
        return 0.0;
    }
    let inter = sa.intersection(&sb).count() as f64;
    (2.0 * inter) / denom
}

pub fn combined_similarity(a: &str, b: &str) -> f64 {
    if a == b {
        return 1.0;
    }
    if a.is_empty() || b.is_empty() {
        return 0.0;
    }
    0.5 * jaro_winkler(a, b, 0.1) + 0.5 * ngram_dice(a, b, 2)
}

pub fn dedup_clusters(items: &[&str], threshold: f64) -> Vec<i32> {
    let n = items.len();
    if n == 0 {
        return Vec::new();
    }
    let mut parent: Vec<usize> = (0..n).collect();
    fn find(parent: &mut [usize], mut x: usize) -> usize {
        while parent[x] != x {
            parent[x] = parent[parent[x]];
            x = parent[x];
        }
        x
    }
    for i in 0..n {
        for j in (i + 1)..n {
            if combined_similarity(items[i], items[j]) >= threshold {
                let ri = find(&mut parent, i);
                let rj = find(&mut parent, j);
                if ri != rj {
                    if ri < rj {
                        parent[rj] = ri;
                    } else {
                        parent[ri] = rj;
                    }
                }
            }
        }
    }
    let mut root_to_id: HashMap<usize, i32> = HashMap::new();
    let mut next_id = 1i32;
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        let r = find(&mut parent, i);
        let id = *root_to_id.entry(r).or_insert_with(|| {
            let v = next_id;
            next_id += 1;
            v
        });
        out.push(id);
    }
    out
}
