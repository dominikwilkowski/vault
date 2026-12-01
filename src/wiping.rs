//! zeroes the memory a thread frees while it works on the decrypted vault
//!
//! the toml parser and serializer keep parts of the vault in buffers of
//! their own and free or move them without clearing them, so the code that
//! calls them runs inside [`wiped`]

use std::{cell::Cell, slice};

use zeroize::Zeroize;

thread_local! {
	// number of `wiped` calls that are running on this thread
	static DEPTH: Cell<usize> = const { Cell::new(0) };
}

/// runs `work` and zeroes every block this thread frees or moves until it
/// returns
pub fn wiped<T>(work: impl FnOnce() -> T) -> T {
	struct Leave;

	impl Drop for Leave {
		fn drop(&mut self) {
			let _ = DEPTH.try_with(|depth| depth.set(depth.get().saturating_sub(1)));
		}
	}

	DEPTH.with(|depth| depth.set(depth.get() + 1));
	let _leave = Leave;
	work()
}

fn is_wiping() -> bool {
	DEPTH.try_with(|depth| depth.get() > 0).unwrap_or(false)
}

/// zeroes a block that is about to be given back, if the thread is inside
/// [`wiped`]
///
/// # Safety
/// `ptr` must point to `size` writable bytes
pub unsafe fn wipe_freed(ptr: *mut u8, size: usize) {
	if size > 0 && is_wiping() {
		unsafe { slice::from_raw_parts_mut(ptr, size) }.zeroize();
	}
}

/// the allocator of normal builds, registered with `#[global_allocator]` in
/// `main.rs`
///
/// test and `leakcheck` builds use `leakcheck::LeakCheck`, which wipes in the
/// same way before it looks at a block
#[cfg(not(any(test, feature = "leakcheck")))]
pub struct Wiping;

#[cfg(not(any(test, feature = "leakcheck")))]
unsafe impl std::alloc::GlobalAlloc for Wiping {
	unsafe fn alloc(&self, layout: std::alloc::Layout) -> *mut u8 {
		unsafe { std::alloc::System.alloc(layout) }
	}

	unsafe fn alloc_zeroed(&self, layout: std::alloc::Layout) -> *mut u8 {
		unsafe { std::alloc::System.alloc_zeroed(layout) }
	}

	unsafe fn dealloc(&self, ptr: *mut u8, layout: std::alloc::Layout) {
		unsafe {
			wipe_freed(ptr, layout.size());
			std::alloc::System.dealloc(ptr, layout);
		}
	}

	unsafe fn realloc(
		&self,
		ptr: *mut u8,
		layout: std::alloc::Layout,
		new_size: usize,
	) -> *mut u8 {
		if !is_wiping() {
			return unsafe { std::alloc::System.realloc(ptr, layout, new_size) };
		}
		// moved by hand so that the old block is zeroed before it is given back
		let new_layout = unsafe {
			std::alloc::Layout::from_size_align_unchecked(new_size, layout.align())
		};
		let new_ptr = unsafe { std::alloc::System.alloc(new_layout) };
		if !new_ptr.is_null() {
			unsafe {
				std::ptr::copy_nonoverlapping(
					ptr,
					new_ptr,
					layout.size().min(new_size),
				);
				wipe_freed(ptr, layout.size());
				std::alloc::System.dealloc(ptr, layout);
			}
		}
		new_ptr
	}
}

#[cfg(test)]
mod tests {
	use super::wiped;
	use crate::leakcheck;

	// unique so that no other test can free a block containing it
	const PROBE: &str = "wiping_probe_inside_77c1";

	#[test]
	fn blocks_freed_inside_wiped_are_zeroed() {
		let index = leakcheck::watch(PROBE.as_bytes());
		wiped(|| {
			// grown once and then dropped: one block is moved, one is freed
			let mut text = String::from(PROBE);
			text.reserve(4096);
			drop(text);
		});
		assert_eq!(leakcheck::hits_for(index), 0);
	}
}
