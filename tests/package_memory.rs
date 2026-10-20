//! Plan 2e Task 3 review M1: a package's entry count is refused from its
//! end records, before the zip crate parses (and allocates for) its whole
//! central directory. Its own test binary, with one test, so the counting
//! allocator sees nothing else.

#[path = "support/zips.rs"]
mod zips;

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};

use trainer::courses::package::{self, MAX_ENTRIES};
use zips::{many_entries, Ending};

/// The system allocator, counting the bytes live now and the most live
/// since the last [`reset_peak`].
struct Counting;

static LIVE: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let p = unsafe { System.alloc(layout) };
        if !p.is_null() {
            let now = LIVE.fetch_add(layout.size(), Ordering::SeqCst) + layout.size();
            PEAK.fetch_max(now, Ordering::SeqCst);
        }
        p
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) };
        LIVE.fetch_sub(layout.size(), Ordering::SeqCst);
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        let p = unsafe { System.realloc(ptr, layout, new_size) };
        if !p.is_null() {
            if new_size >= layout.size() {
                let grow = new_size - layout.size();
                let now = LIVE.fetch_add(grow, Ordering::SeqCst) + grow;
                PEAK.fetch_max(now, Ordering::SeqCst);
            } else {
                LIVE.fetch_sub(layout.size() - new_size, Ordering::SeqCst);
            }
        }
        p
    }
}

#[global_allocator]
static ALLOC: Counting = Counting;

fn reset_peak() -> usize {
    let now = LIVE.load(Ordering::SeqCst);
    PEAK.store(now, Ordering::SeqCst);
    now
}

#[test]
fn entry_cap_is_checked_before_the_central_directory_is_parsed() {
    // The review's package: 270,000 empty entries, about 23 MB, under the
    // 25 MB package cap. Parsed whole, it took ~100 MB before the cap fired.
    let zip = many_entries(270_000, Ending::Zip64);
    assert!(zip.len() <= package::MAX_PACKAGE_BYTES, "{}", zip.len());
    let before = reset_peak();
    let refused = package::read(&zip).unwrap_err();
    let extra = PEAK.load(Ordering::SeqCst) - before;
    let text: Vec<String> = refused.iter().map(ToString::to_string).collect();
    assert!(
        text.iter()
            .any(|t| t.contains(&format!("more than {MAX_ENTRIES} entries"))),
        "{text:?}"
    );
    // A few diagnostics' worth, never a per-entry structure.
    assert!(
        extra < 256 * 1024,
        "reading the refused package allocated {extra} bytes at its peak"
    );
}
