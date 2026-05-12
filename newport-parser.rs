use std::fs::File;
use std::io::{self, BufRead, BufReader, Write};
use std::env;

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

    let mut header_written = false;

    for line in reader.lines() {
        let line = line?;
        let trimmed = line.trim();

        // コメント行をスキップ
        if trimmed.starts_with('!') || trimmed.starts_with(';') || trimmed.is_empty() {
            continue;
        }

        let tokens: Vec<&str> = trimmed.split_whitespace().collect();

        // ヘッダ行の検出（最初のトークンが数値でない場合）
        if !header_written {
            if tokens[0].parse::<f64>().is_err() {
                // ヘッダ行: スペース区切りをカンマ区切りに変換
                let csv_header = tokens.join(",");
                writeln!(output, "# {}", csv_header)?;
                header_written = true;
                continue;
            } else {
                // ヘッダなしデータ: デフォルトヘッダを書く
                writeln!(output, "# Timestamp,Channel A")?;
                header_written = true;
            }
        }

        // データ行: スペース区切りをカンマ区切りに変換
        if !tokens.is_empty() {
            let csv_line = tokens.join(",");
            writeln!(output, "{}", csv_line)?;
        }
    }

    println!("変換完了: {} -> {}", input_path, output_path);
    Ok(())
}
