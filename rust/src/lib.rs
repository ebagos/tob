//! tob ライブラリクレート
//!
//! Markdown ファイルを Obsidian 向けに整形するロジックを提供します。
//! バイナリ (`main.rs`) から呼び出されるほか、統合テストからも直接利用されます。
//!
//! # 変換内容
//! 1. 改行コード (CRLF) を LF に統一
//! 2. 3 行以上連続する空行を 1 行に圧縮
//! 3. 各行末の空白・タブ文字を削除

use std::fs;
use std::path::{Path, PathBuf};

/// コマンドライン引数を解析し、入力の種別に応じて変換処理を実行します。
///
/// # 引数ルール
/// | `-i` | `-o` | 動作 |
/// |------|------|------|
/// | なし | なし | エラー |
/// | なし | あり | エラー |
/// | ファイル | なし | 標準出力へ出力 |
/// | ファイル | ファイル/ディレクトリ | ファイルへ出力 |
/// | ディレクトリ | なし | エラー |
/// | ディレクトリ | ファイル | エラー |
/// | ディレクトリ | ディレクトリ | 一括変換 |
///
/// # Errors
/// 引数の検証失敗またはファイル I/O エラー時に `Err(String)` を返します。
pub fn run(args: &[String]) -> Result<(), String> {
    let (input, output) = parse_args(args)?;

    if input.is_none() && output.is_none() {
        return Err("入力を -i で指定してください".to_string());
    }
    if output.is_some() && input.is_none() {
        return Err("入力が指定されていません".to_string());
    }

    let input_path = Path::new(input.as_deref().unwrap());
    let meta =
        fs::metadata(input_path).map_err(|e| format!("入力パスにアクセスできません: {}", e))?;

    if meta.is_dir() {
        let output_str = output
            .as_deref()
            .ok_or("入力がディレクトリの場合、出力先を -o で指定してください")?;
        run_dir_mode(input_path, Path::new(output_str))
    } else {
        run_file_mode(input_path, output.as_deref().map(Path::new))
    }
}

/// `-i` と `-o` フラグを解析し、入力パスと出力パスを返します。
/// 不明なオプションや値の欠落があった場合はエラーを返します。
///
/// 引数を 2 要素ずつのチャンク（フラグ・値のペア）に分割し、
/// `try_fold` で畳み込むことで可変状態を持たない関数型スタイルで実装しています。
fn parse_args(args: &[String]) -> Result<(Option<String>, Option<String>), String> {
    args.chunks(2)
        .try_fold((None, None), |(input, output), chunk| match chunk {
            [flag, value] => match flag.as_str() {
                "-i" => Ok((Some(value.clone()), output)),
                "-o" => Ok((input, Some(value.clone()))),
                _ => Err(format!("不明なオプション: {flag}")),
            },
            [flag] => Err(format!("'{flag}' には値が必要です")),
            _ => unreachable!(),
        })
}

/// `input_dir` 直下の `.md` ファイルをすべて変換し `output_dir` へ書き出します。
///
/// `output_dir` が存在しない場合は自動的に作成します。
/// `output_dir` が既存の通常ファイルを指す場合はエラーを返します。
///
/// # Errors
/// ディレクトリの作成・読み取り・書き込みに失敗した場合に `Err(String)` を返します。
pub fn run_dir_mode(input_dir: &Path, output_dir: &Path) -> Result<(), String> {
    if output_dir.exists() && !output_dir.is_dir() {
        return Err("入力がディレクトリの場合、出力にファイルは指定できません".to_string());
    }
    fs::create_dir_all(output_dir)
        .map_err(|e| format!("出力ディレクトリを作成できません: {}", e))?;

    fs::read_dir(input_dir)
        .map_err(|e| format!("ディレクトリを読み込めません: {}", e))?
        .try_for_each(|entry| {
            let path = entry.map_err(|e| e.to_string())?.path();
            if path.is_file() && path.extension().and_then(|s| s.to_str()) == Some("md") {
                let dst = output_dir.join(path.file_name().unwrap());
                let content = fs::read_to_string(&path)
                    .map_err(|e| format!("読み込み失敗 {}: {}", path.display(), e))?;
                fs::write(&dst, convert(&content))
                    .map_err(|e| format!("書き込み失敗 {}: {}", dst.display(), e))?;
            }
            Ok::<(), String>(())
        })?;
    println!("変換が完了しました。");
    Ok(())
}

/// `input_file` を変換します。
///
/// - `output` が `None` の場合は標準出力へ書き出します。
/// - `output` がディレクトリを指す場合は、そのディレクトリ内に入力ファイルと同名で書き出します。
/// - `output` がファイルパスの場合は、そのパスへ書き出します。
///
/// # Errors
/// ファイルの読み取り・書き込みに失敗した場合に `Err(String)` を返します。
pub fn run_file_mode(input_file: &Path, output: Option<&Path>) -> Result<(), String> {
    let content =
        fs::read_to_string(input_file).map_err(|e| format!("ファイルを読み込めません: {}", e))?;
    let converted = convert(&content);

    match output {
        None => {
            print!("{}", converted);
            Ok(())
        }
        Some(out_path) => {
            let out_path: PathBuf = if out_path.is_dir() {
                out_path.join(input_file.file_name().unwrap())
            } else {
                out_path.to_path_buf()
            };
            fs::write(&out_path, converted)
                .map_err(|e| format!("出力ファイルを作成できません: {}", e))?;
            println!("変換が完了しました。");
            Ok(())
        }
    }
}

/// Markdown テキストに次の変換を施して返します。
///
/// 1. 改行コード (CRLF) を LF に統一する
/// 2. 3 行以上連続する空行を 1 行に圧縮する
/// 3. 各行末の空白・タブ文字を削除する
///
/// Go 版の `strings.Split` / `strings.Join` と同じ挙動になるよう、
/// 末尾改行の有無はそのまま保持されます。
pub fn convert(text: &str) -> String {
    // CRLF → LF
    let text = text.replace("\r\n", "\n");
    // 3 つ以上連続する改行を 2 つ（空行 1 つ）に縮める
    let text = collapse_blank_lines(&text);
    // 行末の空白・タブを削除（'\n' で split することで末尾改行を保持）
    text.split('\n')
        .map(|l| l.trim_end_matches([' ', '\t']))
        .collect::<Vec<_>>()
        .join("\n")
}

/// 3 つ以上連続する改行文字を 2 つに圧縮します。
///
/// `scan` で連続する `\n` の数を状態として保持しながら各文字を
/// `Option<char>` にマップし、`flatten` で `None`（スキップ対象）を除去します。
/// 正規表現を使わずに O(n) で処理できます。
fn collapse_blank_lines(text: &str) -> String {
    text.chars()
        .scan(0u32, |count, ch| {
            if ch == '\n' {
                *count += 1;
                Some((*count <= 2).then_some(ch))
            } else {
                *count = 0;
                Some(Some(ch))
            }
        })
        .flatten()
        .collect()
}
