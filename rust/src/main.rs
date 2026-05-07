/// プログラムのエントリポイントです。
/// [`tob::run`] がエラーを返した場合は標準エラー出力にメッセージを出力し、
/// 終了コード 1 でプロセスを終了します。
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let Err(e) = tob::run(&args) {
        eprintln!("エラー: {}", e);
        std::process::exit(1);
    }
}
