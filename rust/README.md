# tob — Rust 実装

[プロジェクトトップ](../README.md) | Markdown ファイルを Obsidian 向けに整形する CLI ツールの Rust 実装です。

## 動作環境

- Rust 1.70 以上（2021 edition）
- 実行時の外部依存なし（標準ライブラリのみ）

## ビルド

```bash
cargo build --release
```

ビルド成果物: `target/release/tob`

## 実行

```bash
# ファイルを標準出力へ
./target/release/tob -i note.md

# ファイルを指定ファイルへ
./target/release/tob -i note.md -o out.md

# ディレクトリをまとめて変換
./target/release/tob -i ./input_md -o ./obsidian_ready
```

インターフェースの詳細（フラグ・動作ルール）は[プロジェクト README](../README.md) を参照してください。

## テスト

```bash
cargo test
```

カバレッジを計測する場合（[cargo-llvm-cov](https://github.com/taiki-e/cargo-llvm-cov) が必要）:

```bash
cargo llvm-cov
```

## ドキュメント

rustdoc でクレートドキュメントをブラウザ表示できます。

```bash
cargo doc --open
```

## ファイル構成

```
rust/
├── Cargo.toml          # クレート定義・依存関係
├── src/
│   ├── lib.rs          # 変換ロジック（公開 API）
│   └── main.rs         # エントリポイント
└── tests/
    └── integration.rs  # 統合テスト
```
