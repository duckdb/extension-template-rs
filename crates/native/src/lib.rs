#![cfg_attr(not(any(feature = "std", test)), no_std)]

use duckdb_neo::{Result, duckdb_entrypoint_c_api_v2, extension::Extension};

#[duckdb_entrypoint_c_api_v2(extension_name = "rusty_quack", api_version = "2.0.1")]
pub fn entrypoint(extension: &Extension) -> Result<()> {
    rusty_quack_core::register(extension)
}

/// What `std` would otherwise provide: an allocator, a panic handler and the unwinder symbols
/// that the precompiled `core` references even when built with `panic = "abort"`.
#[cfg(not(any(feature = "std", test)))]
mod no_std_runtime {
    #[global_allocator]
    static ALLOCATOR: libc_alloc::LibcAlloc = libc_alloc::LibcAlloc;

    #[panic_handler]
    fn panic(_info: &core::panic::PanicInfo) -> ! {
        // SAFETY: `abort` has no preconditions.
        unsafe { libc::abort() }
    }

    #[unsafe(no_mangle)]
    extern "C" fn rust_eh_personality() {}

    #[cfg(all(target_os = "linux", target_env = "gnu"))]
    #[link(name = "gcc_s")]
    unsafe extern "C" {}
}
