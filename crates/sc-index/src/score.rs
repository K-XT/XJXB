//! 定点 BM25：idf 千分位、tf 饱和、文档长度归一，结果 u32。
use crate::rules::{BM25_B_MILLI, BM25_K1_MILLI, SCORE_CEIL};
pub fn idf_milli(df: u32, docs: u32) -> u32 {
    if df == 0 || docs == 0 {
        return 0;
    }
    let value = ((f64::from(docs) + 1.0) / (f64::from(df) + 1.0)).ln() + 1.0;
    (value * 1000.0) as u32
}
pub fn bm25_milli(tf: u32, len: u32, avg_len: u32, idf: u32) -> u32 {
    if tf == 0 || avg_len == 0 {
        return 0;
    }
    let k1 = f64::from(BM25_K1_MILLI) / 1000.0;
    let b = f64::from(BM25_B_MILLI) / 1000.0;
    let norm = 1.0 - b + b * f64::from(len) / f64::from(avg_len);
    let numerator = f64::from(tf) * (k1 + 1.0);
    let denominator = f64::from(tf) + k1 * norm;
    let value = f64::from(idf) * numerator / denominator;
    let scaled = value.round() as u64;
    scaled.min(u64::from(SCORE_CEIL)) as u32
}
