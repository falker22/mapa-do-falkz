//! The same window without a game, to look at it: `mapa-do-falkz-teste.exe [data folder]`.
fn main() {
    #[cfg(windows)]
    {
        if let Some(dir) = std::env::args_os().nth(1) {
            // SAFETY: before any other thread starts.
            unsafe { std::env::set_var("TESTE_DATA_DIR", dir) };
        }
        if let Err(e) = mapa_do_falkz::window::run(true) {
            eprintln!("{e}");
        }
    }
}
