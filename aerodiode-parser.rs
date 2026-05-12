use std::env;
use std::fs::File;
use std::io::{self, BufRead, BufReader, Write};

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

        if trimmed.is_empty() {
            continue;
        }

        // セミコロン区切りでトークン化、末尾の空トークンを除去
        let tokens: Vec<&str> = trimmed
            .split(';')
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
            .collect();

        if tokens.is_empty() {
            continue;
        }

        if !header_written {
            // 先頭行をヘッダとして出力
            let header = tokens.join(",");
            if header.starts_with('#') {
                writeln!(output, "{}", header)?;
            } else {
                writeln!(output, "# {}", header)?;
            }
            header_written = true;
        } else {
            // データ行
            writeln!(output, "{}", tokens.join(","))?;
        }
    }

    println!("変換完了: {} -> {}", input_path, output_path);
    Ok(())
}
