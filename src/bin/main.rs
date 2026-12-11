//! `hash-bench` CLI. All logic lives in [`hash_bench::cli`] so the iOS runner
//! app can call the exact same entry point through `mobile/ios/ffi`.

use std::process::ExitCode;

fn main() -> ExitCode {
    ExitCode::from(hash_bench::cli::main_with_args(std::env::args()) as u8)
}
