//! In a browser: what the page gives the game. The page (`play/` in the
//! website's repository) may hand over the same arguments the program takes
//! on a command line, read from its own address - `play/?seed=7&map=fjord`
//! is `--seed 7 --map fjord` - through two functions it adds to macroquad's
//! loader (`miniquad_add_plugin`). A page that adds none gives no arguments:
//! the loader stands in for a function that is missing, and it answers 0.

// (Functions of the page's: the loader hands them over as it does its own, as `env`.)
#[link(wasm_import_module = "env")]
unsafe extern "C" {
    /// How long the page's arguments are, in bytes.
    fn af_args_len() -> u32;
    /// The page's arguments written at `at`: UTF-8, one to a line.
    fn af_args_read(at: *mut u8);
}

/// The version of this hand-over, which the loader checks against the page's.
#[unsafe(no_mangle)]
pub extern "C" fn ashenfort_crate_version() -> u32 {
    1
}

/// The arguments the page hands over, as `std::env::args` has them.
pub fn args() -> Vec<String> {
    let n = unsafe { af_args_len() } as usize;
    let mut bytes = vec![0u8; n];
    if n > 0 {
        unsafe { af_args_read(bytes.as_mut_ptr()) };
    }
    String::from_utf8_lossy(&bytes).lines().filter(|l| !l.is_empty()).map(str::to_string).collect()
}
