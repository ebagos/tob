# tob — Go 実装

[プロジェクトトップ](../README.md) | Markdown ファイルを Obsidian 向けに整形する CLI ツールの Go 実装です。

## 動作環境

- Go 1.21 以上
- 外部依存なし（標準ライブラリのみ）

## ビルド

```bash
go build -o tob .
```

## 実行

```bash
# ファイルを標準出力へ
tob -i note.md

# ファイルを指定ファイルへ
tob -i note.md -o out.md

# ディレクトリをまとめて変換
tob -i ./input_md -o ./obsidian_ready
```

インターフェースの詳細（フラグ・動作ルール）は[プロジェクト README](../README.md) を参照してください。

## テスト

```bash
go test ./...
```

カバレッジを計測する場合:

```bash
go test -coverprofile=coverage.out ./...
go tool cover -html=coverage.out   # ブラウザでレポートを表示
```

## ドキュメント

godoc でパッケージドキュメントを参照できます。

```bash
go doc -all
```

## ファイル構成

```
golang/
├── main.go        # エントリポイントおよび全ロジック
├── main_test.go   # ユニットテスト
└── go.mod         # モジュール定義
```
