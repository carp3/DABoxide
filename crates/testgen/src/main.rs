//! Writes a test signal to a file: `daboxide-testgen FILE [SECONDS] [SNR]`.

use daboxide_testgen::Multiplex;

fn main() -> std::io::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(path) = args.first() else {
        eprintln!("usage: daboxide-testgen FILE [SECONDS] [SNR]");
        std::process::exit(2);
    };
    let number = |i: usize, default| args.get(i).and_then(|v| v.parse().ok()).unwrap_or(default);
    let multiplex = Multiplex {
        snr: number(2, 25.0),
        ..Multiplex::demo()
    };
    std::fs::write(path, multiplex.samples(number(1, 10.0)))
}
