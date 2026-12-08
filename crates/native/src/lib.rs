#![cfg_attr(not(any(feature = "std", test)), no_std)]
// Without `std` a panic aborts the whole DuckDB process, so flag code that can panic.
#![cfg_attr(
    not(feature = "std"),
    warn(
        clippy::expect_used,
        clippy::indexing_slicing,
        clippy::panic,
        clippy::todo,
        clippy::unimplemented,
        clippy::unwrap_used
    )
)]

use duckdb_neo::{Result, duckdb_entrypoint_c_api_v2, extension::Extension};

#[duckdb_entrypoint_c_api_v2(extension_name = "rusty_quack", api_version = "2.0.1")]
pub fn entrypoint(extension: &Extension) -> Result<()> {
    rusty_quack_core::register(extension)
}

/// What `std` would otherwise provide: an allocator, a panic handler that reports to stderr before
/// aborting, and the unwinder symbols the precompiled `core` references even with `panic = "abort"`.
#[cfg(not(any(feature = "std", test)))]
mod no_std_runtime {
    use core::fmt::{self, Write};

    #[global_allocator]
    static ALLOCATOR: libc_alloc::LibcAlloc = libc_alloc::LibcAlloc;

    struct Stderr;

    impl Write for Stderr {
        fn write_str(&mut self, text: &str) -> fmt::Result {
            let mut bytes = text.as_bytes();
            while !bytes.is_empty() {
                // SAFETY: `bytes` is valid for `bytes.len()` bytes.
                let written = unsafe { libc::write(2, bytes.as_ptr().cast(), bytes.len() as _) };
                match usize::try_from(written) {
                    Ok(written) if written > 0 => bytes = bytes.get(written..).unwrap_or_default(),
                    _ => return Err(fmt::Error),
                }
            }
            Ok(())
        }
    }

    #[panic_handler]
    fn panic(info: &core::panic::PanicInfo) -> ! {
        let _ = writeln!(Stderr, "rusty_quack: {info}");
        // SAFETY: `abort` has no preconditions.
        unsafe { libc::abort() }
    }

    // Nothing can unwind with `panic = "abort"`, but a foreign exception reaching Rust frames would.
    #[unsafe(no_mangle)]
    extern "C" fn rust_eh_personality() -> ! {
        // SAFETY: `abort` has no preconditions.
        unsafe { libc::abort() }
    }

    #[cfg(all(target_os = "linux", target_env = "gnu"))]
    #[link(name = "gcc_s")]
    unsafe extern "C" {}
}
