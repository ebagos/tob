// Package main は Markdown ファイルを Obsidian 向けに整形する CLI ツール tob を提供します。
//
// 使い方:
//
//	tob -i <入力ファイルまたはディレクトリ> [-o <出力ファイルまたはディレクトリ>]
//
// 出力先を省略した場合、入力がファイルのときは標準出力へ書き出します。
package main

import (
	"flag"
	"fmt"
	"io"
	"os"
	"path/filepath"
	"regexp"
	"strings"
)

// main はプログラムのエントリポイントです。
// run がエラーを返した場合は標準エラー出力にメッセージを出力し、終了コード 1 で終了します。
func main() {
	if err := run(os.Args[1:]); err != nil {
		fmt.Fprintln(os.Stderr, "エラー: "+err.Error())
		os.Exit(1)
	}
}

// run はコマンドライン引数を解析し、入力の種別に応じて runDirMode または runFileMode へ
// 処理を委譲します。
//
// 引数ルール:
//   - 引数なし、または出力のみ指定: エラー
//   - -i にファイル、-o 省略: 標準出力へ変換結果を書き出す
//   - -i にディレクトリ、-o 省略: エラー
//   - -i にディレクトリ、-o にファイル: エラー
func run(args []string) error {
	fs := flag.NewFlagSet("tob", flag.ContinueOnError)
	var inputPath, outputPath string
	fs.StringVar(&inputPath, "i", "", "入力ファイルまたはディレクトリ")
	fs.StringVar(&outputPath, "o", "", "出力ファイルまたはディレクトリ（省略時は標準出力）")
	if err := fs.Parse(args); err != nil {
		return err
	}

	inputSpecified := inputPath != ""
	outputSpecified := outputPath != ""

	if !inputSpecified && !outputSpecified {
		return fmt.Errorf("入力を -i で指定してください")
	}
	if outputSpecified && !inputSpecified {
		return fmt.Errorf("入力が指定されていません")
	}

	inputInfo, err := os.Stat(inputPath)
	if err != nil {
		return fmt.Errorf("入力パスにアクセスできません: %w", err)
	}

	if inputInfo.IsDir() {
		return runDirMode(inputPath, outputPath, outputSpecified)
	}
	return runFileMode(inputPath, outputPath, outputSpecified)
}

// runDirMode は inputDir 配下の .md ファイルを再帰的に走査して変換し、
// outputDir へ書き出します（サブディレクトリのファイルも outputDir 直下にフラット展開）。
// outputSpecified が false、または outputDir が既存ファイルを指す場合はエラーを返します。
func runDirMode(inputDir, outputDir string, outputSpecified bool) error {
	if !outputSpecified {
		return fmt.Errorf("入力がディレクトリの場合、出力先を -o で指定してください")
	}
	info, err := os.Stat(outputDir)
	if err == nil && !info.IsDir() {
		return fmt.Errorf("入力がディレクトリの場合、出力にファイルは指定できません")
	}
	if err := os.MkdirAll(outputDir, os.ModePerm); err != nil {
		return fmt.Errorf("出力ディレクトリを作成できません: %v", err)
	}
	err = filepath.Walk(inputDir, func(path string, info os.FileInfo, err error) error {
		if err != nil {
			return err
		}
		if !info.IsDir() && strings.HasSuffix(info.Name(), ".md") {
			f, err := os.Create(filepath.Join(outputDir, info.Name()))
			if err != nil {
				return err
			}
			defer f.Close()
			return convertFileToWriter(path, f)
		}
		return nil
	})
	if err != nil {
		return err
	}
	fmt.Println("変換が完了しました。")
	return nil
}

// runFileMode は inputFile を変換します。
// outputSpecified が false の場合は標準出力へ書き出します。
// outputPath がディレクトリを指す場合は、そのディレクトリ内に入力ファイルと同名で書き出します。
func runFileMode(inputFile, outputPath string, outputSpecified bool) error {
	if !outputSpecified {
		return convertFileToWriter(inputFile, os.Stdout)
	}
	info, err := os.Stat(outputPath)
	if err == nil && info.IsDir() {
		outputPath = filepath.Join(outputPath, filepath.Base(inputFile))
	}
	f, err := os.Create(outputPath)
	if err != nil {
		return fmt.Errorf("出力ファイルを作成できません: %v", err)
	}
	defer f.Close()
	if err := convertFileToWriter(inputFile, f); err != nil {
		return err
	}
	fmt.Println("変換が完了しました。")
	return nil
}

// convertFileToWriter は src を読み込み、convert を適用した結果を w へ書き込みます。
func convertFileToWriter(src string, w io.Writer) error {
	content, err := os.ReadFile(src)
	if err != nil {
		return err
	}
	_, err = fmt.Fprint(w, convert(string(content)))
	return err
}

// convert は Markdown テキストに次の変換を施して返します。
//
//  1. 改行コード（CRLF）を LF に統一する
//  2. 3 行以上連続する空行を 1 つの空行（改行 2 個）に圧縮する
//  3. 各行末の空白・タブ文字を削除する
func convert(text string) string {
	// CRLF → LF
	text = strings.ReplaceAll(text, "\r\n", "\n")
	// 3 つ以上連続する改行を 2 つ（空行 1 つ）に縮める
	re := regexp.MustCompile(`\n{3,}`)
	text = re.ReplaceAllString(text, "\n\n")
	// 行末の空白・タブを削除
	lines := strings.Split(text, "\n")
	for i, line := range lines {
		lines[i] = strings.TrimRight(line, " \t")
	}
	return strings.Join(lines, "\n")
}
