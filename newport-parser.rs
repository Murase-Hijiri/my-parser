use std::fs::File;
use std::io::{self, BufRead, BufReader, Write};
use std::env;

// 固定列名（必要に応じてここを変更）
const COLUMN_NAMES: &[&str] = &["time_s", "power_w"];

fn main() -> io::Result<()> {
    let args: Vec<String> = env::args().collect();
    let (input_path, output_path) = match args.len() {
        3 => (args[1].clone(), args[2].clone()),
        2 => (args[1].clone(), "output.csv".to_string()),
        _ => {
            eprintln!("Usage: {} <input_file> [output_file]", args[0]);
            std::process::exit(1);
        }
    };

    let input = File::open(&input_path)?;
    let reader = BufReader::new(input);
    let mut output = File::create(&output_path)?;

    // 固定ヘッダを最初に書く
    writeln!(output, "{}", COLUMN_NAMES.join(","))?;

    for line in reader.lines() {
        let line = line?;
        let trimmed = line.trim();

        // コメント行・空行をスキップ
        if trimmed.starts_with('!') || trimmed.starts_with(';') || trimmed.is_empty() {
            continue;
        }

        let tokens: Vec<&str> = trimmed.split_whitespace().collect();
        if tokens.is_empty() { continue; }

        // 1列目が数値でない行（元ヘッダ）はスキップ
        if tokens[0].parse::<f64>().is_err() {
            continue;
        }

        writeln!(output, "{}", tokens.join(","))?;
    }

    println!("変換完了: {} -> {}", input_path, output_path);
    Ok(())
}
