use pgrx::datum::Array;
use pgrx::prelude::*;

mod distance;
mod normalize;

::pgrx::pg_module_magic!(name, version);

#[pg_extern(immutable, parallel_safe)]
fn guimeiyu_levenshtein(a: &str, b: &str, max_dist: default!(Option<i32>, "NULL")) -> i32 {
    distance::levenshtein(a, b, max_dist)
}

#[pg_extern(immutable, parallel_safe)]
fn guimeiyu_damerau_levenshtein(a: &str, b: &str) -> i32 {
    distance::damerau_levenshtein(a, b)
}

#[pg_extern(immutable, parallel_safe)]
fn guimeiyu_levenshtein_sim(a: &str, b: &str) -> f64 {
    distance::levenshtein_sim(a, b)
}

#[pg_extern(immutable, parallel_safe)]
fn guimeiyu_jaro(a: &str, b: &str) -> f64 {
    distance::jaro(a, b)
}

#[pg_extern(immutable, parallel_safe)]
fn guimeiyu_jaro_winkler(a: &str, b: &str, prefix_scale: default!(f64, 0.1)) -> f64 {
    distance::jaro_winkler(a, b, prefix_scale)
}

#[pg_extern(immutable, parallel_safe)]
fn guimeiyu_ngram_jaccard(a: &str, b: &str, n: default!(i32, 2)) -> f64 {
    distance::ngram_jaccard(a, b, n)
}

#[pg_extern(immutable, parallel_safe)]
fn guimeiyu_ngram_dice(a: &str, b: &str, n: default!(i32, 2)) -> f64 {
    distance::ngram_dice(a, b, n)
}

#[pg_extern(immutable, parallel_safe)]
fn guimeiyu_normalize_cjk(s: &str) -> String {
    normalize::normalize_cjk(s)
}

#[pg_extern(immutable, parallel_safe)]
fn guimeiyu_normalize_tw_company(name: &str) -> String {
    normalize::normalize_tw_company(name)
}

#[pg_extern(immutable, parallel_safe)]
fn guimeiyu_normalize_tw_address(addr: &str) -> String {
    normalize::normalize_tw_address(addr)
}

#[pg_extern(immutable, parallel_safe)]
fn guimeiyu_tw_tax_id_valid(tax_id: &str) -> bool {
    normalize::tw_tax_id_valid(tax_id)
}

#[pg_extern(immutable, parallel_safe)]
fn guimeiyu_tw_national_id_valid(id: &str) -> bool {
    normalize::tw_national_id_valid(id)
}

#[pg_extern(immutable, parallel_safe)]
fn guimeiyu_best_match(
    query: &str,
    candidates: Array<&str>,
    min_sim: default!(f64, 0.0),
) -> Option<String> {
    let q = normalize::normalize_cjk(query);
    let mut best_score = min_sim;
    let mut best_cand: Option<&str> = None;
    for cand in candidates.iter().flatten() {
        let nc = normalize::normalize_cjk(cand);
        let sc = distance::combined_similarity(&q, &nc);
        if sc >= best_score {
            best_score = sc;
            best_cand = Some(cand);
        }
    }
    best_cand.map(|s| s.to_string())
}

#[pg_extern(immutable, parallel_safe)]
fn guimeiyu_best_match_score(query: &str, candidates: Array<&str>) -> f64 {
    let q = normalize::normalize_cjk(query);
    let mut best_score = 0.0f64;
    for cand in candidates.iter().flatten() {
        let nc = normalize::normalize_cjk(cand);
        let sc = distance::combined_similarity(&q, &nc);
        if sc > best_score {
            best_score = sc;
        }
    }
    best_score
}

#[pg_extern(immutable, parallel_safe)]
fn guimeiyu_fuzzy_match_company(a: &str, b: &str) -> f64 {
    let na = normalize::normalize_tw_company(a);
    let nb = normalize::normalize_tw_company(b);
    distance::combined_similarity(&na, &nb)
}

#[pg_extern(immutable, parallel_safe)]
fn guimeiyu_dedup_clusters(items: Array<&str>, threshold: default!(f64, 0.85)) -> Vec<i32> {
    let normalized: Vec<String> = items
        .iter()
        .map(|opt| opt.map(normalize::normalize_cjk).unwrap_or_default())
        .collect();
    let refs: Vec<&str> = normalized.iter().map(|s| s.as_str()).collect();
    distance::dedup_clusters(&refs, threshold)
}
