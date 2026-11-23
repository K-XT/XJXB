#![allow(dead_code)]
//! 零依赖测试支撑：路径、JSON 与 SHA-256。

pub mod docsfix;
pub mod fixture;
pub mod json;
pub mod sha256;

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};

struct Counting;
static CURRENT: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let pointer = unsafe { System.alloc(layout) };
        if !pointer.is_null() {
            let current = CURRENT.fetch_add(layout.size(), Ordering::Relaxed) + layout.size();
            PEAK.fetch_max(current, Ordering::Relaxed);
        }
        pointer
    }
    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
        CURRENT.fetch_sub(layout.size(), Ordering::Relaxed);
        unsafe { System.dealloc(pointer, layout) };
    }
}

#[global_allocator]
static ALLOCATOR: Counting = Counting;

/// 当前堆占用（字节）。
pub fn current_bytes() -> usize {
    CURRENT.load(Ordering::Relaxed)
}

/// 将峰值基线重置为当前占用。
pub fn reset_peak() {
    PEAK.store(CURRENT.load(Ordering::Relaxed), Ordering::Relaxed);
}

/// 自 `reset_peak` 以来的峰值占用（字节）。
pub fn peak_bytes() -> usize {
    PEAK.load(Ordering::Relaxed)
}
/// 第 `percent` 百分位（升序样本）。
pub fn percentile(values: &[f64], percent: usize) -> f64 {
    let index = (values.len() * percent / 100).saturating_sub(1);
    values[index.min(values.len() - 1)]
}

/// 预算判定。
pub fn verdict(value: f64, budget: f64) -> &'static str {
    if value <= budget { "pass" } else { "fail" }
}
