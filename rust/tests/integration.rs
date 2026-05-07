use std::fs;
use std::path::{Path, PathBuf};
use tempfile::TempDir;
use tob::{convert, run, run_dir_mode, run_file_mode};

fn tmp() -> TempDir {
    tempfile::tempdir().unwrap()
}

fn write_file(dir: &Path, name: &str, content: &str) -> PathBuf {
    let path = dir.join(name);
    fs::write(&path, content).unwrap();
    path
}

fn args(v: &[&str]) -> Vec<String> {
    v.iter().map(|s| s.to_string()).collect()
}

// --- convert ---

#[test]
fn convert_crlf_to_lf() {
    assert_eq!(convert("line1\r\nline2"), "line1\nline2");
}

#[test]
fn convert_collapses_3_newlines() {
    assert_eq!(convert("a\n\n\nb"), "a\n\nb");
}

#[test]
fn convert_collapses_4_or_more_newlines() {
    assert_eq!(convert("a\n\n\n\nb"), "a\n\nb");
}

#[test]
fn convert_preserves_exactly_2_newlines() {
    assert_eq!(convert("a\n\nb"), "a\n\nb");
}

#[test]
fn convert_removes_trailing_spaces() {
    assert_eq!(convert("line   \nend"), "line\nend");
}

#[test]
fn convert_removes_trailing_tabs() {
    assert_eq!(convert("line\t\nend"), "line\nend");
}

#[test]
fn convert_combined() {
    assert_eq!(convert("hello   \r\n\r\n\r\nworld\t"), "hello\n\nworld");
}

#[test]
fn convert_empty_string() {
    assert_eq!(convert(""), "");
}

#[test]
fn convert_no_change_needed() {
    assert_eq!(convert("simple"), "simple");
}

#[test]
fn convert_preserves_trailing_newline() {
    assert_eq!(convert("line\n"), "line\n");
}

// --- run_file_mode ---

#[test]
fn file_mode_stdout_returns_ok() {
    let dir = tmp();
    let f = write_file(dir.path(), "input.md", "hello\r\nworld");
    assert!(run_file_mode(&f, None).is_ok());
}

#[test]
fn file_mode_writes_to_new_file() {
    let dir = tmp();
    let f = write_file(dir.path(), "input.md", "hello   \r\n\r\n\r\nworld");
    let out = dir.path().join("out.md");
    assert!(run_file_mode(&f, Some(&out)).is_ok());
    let content = fs::read_to_string(&out).unwrap();
    assert!(content.contains("hello"));
    assert!(content.contains("world"));
    assert!(!content.contains('\r'));
}

#[test]
fn file_mode_writes_to_existing_directory() {
    let dir = tmp();
    let f = write_file(dir.path(), "input.md", "content");
    let out_dir = tmp();
    assert!(run_file_mode(&f, Some(out_dir.path())).is_ok());
    assert!(out_dir.path().join("input.md").exists());
}

#[test]
fn file_mode_error_on_nonexistent_input() {
    assert!(run_file_mode(Path::new("/nonexistent/input.md"), None).is_err());
}

#[test]
fn file_mode_error_on_unwritable_output() {
    let dir = tmp();
    let f = write_file(dir.path(), "input.md", "content");
    assert!(run_file_mode(&f, Some(Path::new("/nonexistent/dir/out.md"))).is_err());
}

// --- run_dir_mode ---

#[test]
fn dir_mode_converts_md_files_to_new_dir() {
    let in_dir = tmp();
    write_file(in_dir.path(), "a.md", "hello   \r\n\r\n\r\nworld");
    write_file(in_dir.path(), "b.md", "foo\r\nbar");
    write_file(in_dir.path(), "skip.txt", "ignored");

    let out_dir = tmp();
    let new_out = out_dir.path().join("converted");
    assert!(run_dir_mode(in_dir.path(), &new_out).is_ok());

    let a = fs::read_to_string(new_out.join("a.md")).unwrap();
    assert!(a.contains("hello") && a.contains("world"));
    assert!(!a.contains('\r'));

    let b = fs::read_to_string(new_out.join("b.md")).unwrap();
    assert!(!b.contains('\r'));

    assert!(!new_out.join("skip.txt").exists());
}

#[test]
fn dir_mode_converts_to_existing_dir() {
    let in_dir = tmp();
    write_file(in_dir.path(), "test.md", "content\r\n");
    let out_dir = tmp();
    assert!(run_dir_mode(in_dir.path(), out_dir.path()).is_ok());
    assert!(out_dir.path().join("test.md").exists());
}

#[test]
fn dir_mode_error_when_output_is_existing_file() {
    let in_dir = tmp();
    let out_dir = tmp();
    let out_file = write_file(out_dir.path(), "out.md", "");
    assert!(run_dir_mode(in_dir.path(), &out_file).is_err());
}

// --- run ---

#[test]
fn run_no_args_returns_error() {
    assert!(run(&[]).is_err());
}

#[test]
fn run_output_only_returns_error() {
    let dir = tmp();
    assert!(run(&args(&["-o", dir.path().to_str().unwrap()])).is_err());
}

#[test]
fn run_nonexistent_input_returns_error() {
    assert!(run(&args(&["-i", "/nonexistent/path.md"])).is_err());
}

#[test]
fn run_file_to_stdout() {
    let dir = tmp();
    let f = write_file(dir.path(), "input.md", "hello\r\nworld");
    assert!(run(&args(&["-i", f.to_str().unwrap()])).is_ok());
}

#[test]
fn run_file_to_file() {
    let dir = tmp();
    let f = write_file(dir.path(), "input.md", "hello\r\nworld");
    let out = dir.path().join("out.md");
    assert!(run(&args(&[
        "-i",
        f.to_str().unwrap(),
        "-o",
        out.to_str().unwrap()
    ]))
    .is_ok());
    let content = fs::read_to_string(&out).unwrap();
    assert!(content.contains("hello"));
}

#[test]
fn run_dir_to_dir() {
    let in_dir = tmp();
    write_file(in_dir.path(), "test.md", "content\r\n");
    let out_base = tmp();
    let new_out = out_base.path().join("out");
    assert!(run(&args(&[
        "-i",
        in_dir.path().to_str().unwrap(),
        "-o",
        new_out.to_str().unwrap(),
    ]))
    .is_ok());
}

#[test]
fn run_dir_without_output_returns_error() {
    let dir = tmp();
    assert!(run(&args(&["-i", dir.path().to_str().unwrap()])).is_err());
}

#[test]
fn run_dir_with_file_output_returns_error() {
    let in_dir = tmp();
    let out_dir = tmp();
    let out_file = write_file(out_dir.path(), "out.md", "");
    assert!(run(&args(&[
        "-i",
        in_dir.path().to_str().unwrap(),
        "-o",
        out_file.to_str().unwrap(),
    ]))
    .is_err());
}

/// 不明なフラグ単体（値なし）はエラーになる
#[test]
fn run_unknown_flag_without_value_returns_error() {
    assert!(run(&args(&["--unknown"])).is_err());
}

/// 不明なフラグに値が続いていてもエラーになる
#[test]
fn run_unknown_flag_with_value_returns_error() {
    assert!(run(&args(&["--unknown", "val"])).is_err());
}

#[test]
fn run_i_without_value_returns_error() {
    assert!(run(&args(&["-i"])).is_err());
}

#[test]
fn run_o_without_value_returns_error() {
    let dir = tmp();
    let f = write_file(dir.path(), "input.md", "x");
    assert!(run(&args(&["-i", f.to_str().unwrap(), "-o"])).is_err());
}
