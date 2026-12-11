//! C entry point for the iOS runner app (`mobile/ios`).
//!
//! iOS cannot execute a bare command-line binary, so the runner app links
//! this static library and forwards its launch arguments here. Everything
//! else — argument parsing, the benchmark, provenance, the report — is the
//! exact same code path as the desktop `hash-bench` binary.

use std::ffi::{CStr, c_char, c_int};

/// Run the `hash-bench` CLI with C-style `argc`/`argv` and return its exit code.
///
/// # Safety
/// `argv` must point to `argc` valid, NUL-terminated C strings.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hash_bench_main(argc: c_int, argv: *const *const c_char) -> c_int {
    let args: Vec<String> = (0..argc.max(0) as usize)
        .map(|i| {
            // SAFETY: the caller guarantees `argc` valid C strings.
            unsafe { CStr::from_ptr(*argv.add(i)) }
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    hash_bench::cli::main_with_args(args)
}
