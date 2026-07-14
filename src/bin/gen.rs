use oil_king_tools::gen;
use std::io::{BufRead, Write};
use std::path::PathBuf;

fn main() {
    let mut args = std::env::args().skip(1);
    let seeds = match args.next() {
        Some(s) if s != "--dir" && s != "-d" => PathBuf::from(s),
        _ => {
            eprintln!("Usage: gen <seeds.txt> [--dir <input-directory>]");
            std::process::exit(1);
        }
    };
    let mut dir = PathBuf::from("in");
    while let Some(arg) = args.next() {
        if arg == "--dir" || arg == "-d" {
            dir = args.next().map(PathBuf::from).unwrap_or_else(|| {
                eprintln!("{} requires a directory", arg);
                std::process::exit(1);
            });
        } else {
            eprintln!("Unknown option: {}", arg);
            std::process::exit(1);
        }
    }
    std::fs::create_dir_all(&dir).unwrap();
    let file = std::fs::File::open(&seeds).unwrap_or_else(|e| panic!("cannot open {}: {}", seeds.display(), e));
    for (id, line) in std::io::BufReader::new(file).lines().filter_map(Result::ok).filter(|s| !s.trim().is_empty()).enumerate() {
        let seed: u64 = line.trim().parse().unwrap_or_else(|_| panic!("invalid seed: {}", line));
        let mut out = std::io::BufWriter::new(std::fs::File::create(dir.join(format!("{:04}.txt", id))).unwrap());
        write!(out, "{}", gen(seed)).unwrap();
    }
}
