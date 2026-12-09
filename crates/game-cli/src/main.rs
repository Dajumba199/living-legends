use std::io;

fn main() {
    let dir = game_cli::data_dir();
    let stdin = io::stdin();
    let stdout = io::stdout();
    let mut input = stdin.lock();
    let mut output = stdout.lock();
    if let Err(e) = game_cli::run(&dir, &mut input, &mut output) {
        eprintln!("error: {e}");
        std::process::exit(1);
    }
}
