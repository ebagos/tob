package main

import (
	"bytes"
	"os"
	"path/filepath"
	"strings"
	"testing"
)

// writeTempFile は指定の内容で一時ファイルを作成してパスを返す。
func writeTempFile(t *testing.T, content string) string {
	t.Helper()
	f, err := os.CreateTemp(t.TempDir(), "tob_test_*.md")
	if err != nil {
		t.Fatal(err)
	}
	f.WriteString(content)
	f.Close()
	return f.Name()
}

// captureStdout は f の実行中の os.Stdout への出力を文字列として返す。
func captureStdout(t *testing.T, f func()) string {
	t.Helper()
	r, w, err := os.Pipe()
	if err != nil {
		t.Fatal(err)
	}
	old := os.Stdout
	os.Stdout = w
	f()
	w.Close()
	os.Stdout = old
	var buf bytes.Buffer
	buf.ReadFrom(r)
	return buf.String()
}

// --- convert ---

func TestConvert(t *testing.T) {
	tests := []struct {
		name  string
		input string
		want  string
	}{
		{"CRLF to LF", "line1\r\nline2", "line1\nline2"},
		{"3+ newlines collapsed", "a\n\n\n\nb", "a\n\nb"},
		{"exactly 2 newlines preserved", "a\n\nb", "a\n\nb"},
		{"trailing spaces removed", "line1   \nline2\t", "line1\nline2"},
		{"trailing tab removed", "line\t", "line"},
		{"combined CRLF + blanks + spaces", "hello   \r\n\r\n\r\nworld\t", "hello\n\nworld"},
		{"empty string", "", ""},
		{"no change needed", "simple", "simple"},
	}
	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			if got := convert(tt.input); got != tt.want {
				t.Errorf("got %q, want %q", got, tt.want)
			}
		})
	}
}

// --- convertFileToWriter ---

func TestConvertFileToWriter(t *testing.T) {
	t.Run("error on non-existent file", func(t *testing.T) {
		err := convertFileToWriter("/nonexistent/path.md", &bytes.Buffer{})
		if err == nil {
			t.Error("expected error, got nil")
		}
	})

	t.Run("converts valid file", func(t *testing.T) {
		src := writeTempFile(t, "hello   \r\n\r\n\r\nworld")
		var buf bytes.Buffer
		if err := convertFileToWriter(src, &buf); err != nil {
			t.Fatalf("unexpected error: %v", err)
		}
		got := buf.String()
		if !strings.Contains(got, "hello") || !strings.Contains(got, "world") {
			t.Errorf("unexpected output: %q", got)
		}
		if strings.Contains(got, "\r") {
			t.Error("output still contains CR")
		}
	})
}

// --- runFileMode ---

func TestRunFileMode(t *testing.T) {
	input := writeTempFile(t, "test   \r\n\r\n\r\ncontent")

	t.Run("writes to stdout when output not specified", func(t *testing.T) {
		var err error
		out := captureStdout(t, func() {
			err = runFileMode(input, "", false)
		})
		if err != nil {
			t.Fatalf("unexpected error: %v", err)
		}
		if !strings.Contains(out, "test") {
			t.Errorf("expected content in stdout, got: %q", out)
		}
	})

	t.Run("writes to new file", func(t *testing.T) {
		dst := filepath.Join(t.TempDir(), "out.md")
		captureStdout(t, func() {
			if err := runFileMode(input, dst, true); err != nil {
				t.Fatalf("unexpected error: %v", err)
			}
		})
		content, _ := os.ReadFile(dst)
		if !strings.Contains(string(content), "test") {
			t.Errorf("unexpected file content: %q", string(content))
		}
	})

	t.Run("writes to existing directory using basename", func(t *testing.T) {
		dir := t.TempDir()
		captureStdout(t, func() {
			if err := runFileMode(input, dir, true); err != nil {
				t.Fatalf("unexpected error: %v", err)
			}
		})
		expected := filepath.Join(dir, filepath.Base(input))
		if _, err := os.Stat(expected); os.IsNotExist(err) {
			t.Errorf("expected output file %s to exist", expected)
		}
	})

	t.Run("error on unwritable output path", func(t *testing.T) {
		if err := runFileMode(input, "/nonexistent/dir/out.md", true); err == nil {
			t.Error("expected error, got nil")
		}
	})

	t.Run("error on non-existent input", func(t *testing.T) {
		if err := runFileMode("/nonexistent.md", "", false); err == nil {
			t.Error("expected error, got nil")
		}
	})
}

// --- runDirMode ---

func TestRunDirMode(t *testing.T) {
	inputDir := t.TempDir()
	os.WriteFile(filepath.Join(inputDir, "a.md"), []byte("hello   \r\n\r\n\r\nworld"), 0644)
	os.WriteFile(filepath.Join(inputDir, "b.md"), []byte("foo\r\nbar"), 0644)
	os.WriteFile(filepath.Join(inputDir, "skip.txt"), []byte("ignored"), 0644)

	t.Run("error when output not specified", func(t *testing.T) {
		if err := runDirMode(inputDir, "", false); err == nil {
			t.Error("expected error, got nil")
		}
	})

	t.Run("error when output is existing file", func(t *testing.T) {
		f := writeTempFile(t, "")
		if err := runDirMode(inputDir, f, true); err == nil {
			t.Error("expected error, got nil")
		}
	})

	t.Run("converts md files to new directory", func(t *testing.T) {
		outDir := filepath.Join(t.TempDir(), "out")
		captureStdout(t, func() {
			if err := runDirMode(inputDir, outDir, true); err != nil {
				t.Fatalf("unexpected error: %v", err)
			}
		})
		for _, name := range []string{"a.md", "b.md"} {
			content, err := os.ReadFile(filepath.Join(outDir, name))
			if err != nil {
				t.Errorf("missing output file %s: %v", name, err)
				continue
			}
			if strings.Contains(string(content), "\r") {
				t.Errorf("file %s still contains CR", name)
			}
		}
		if _, err := os.Stat(filepath.Join(outDir, "skip.txt")); !os.IsNotExist(err) {
			t.Error("non-md file should not appear in output")
		}
	})

	t.Run("converts md files to existing directory", func(t *testing.T) {
		outDir := t.TempDir()
		captureStdout(t, func() {
			if err := runDirMode(inputDir, outDir, true); err != nil {
				t.Fatalf("unexpected error: %v", err)
			}
		})
	})
}

// --- run ---

func TestRun(t *testing.T) {
	input := writeTempFile(t, "hello\r\nworld")

	t.Run("error on no args", func(t *testing.T) {
		if err := run([]string{}); err == nil {
			t.Error("expected error, got nil")
		}
	})

	t.Run("error on output only", func(t *testing.T) {
		if err := run([]string{"-o", t.TempDir()}); err == nil {
			t.Error("expected error, got nil")
		}
	})

	t.Run("error on non-existent input", func(t *testing.T) {
		if err := run([]string{"-i", "/nonexistent/path.md"}); err == nil {
			t.Error("expected error, got nil")
		}
	})

	t.Run("file input to stdout", func(t *testing.T) {
		var err error
		out := captureStdout(t, func() {
			err = run([]string{"-i", input})
		})
		if err != nil {
			t.Fatalf("unexpected error: %v", err)
		}
		if !strings.Contains(out, "hello") {
			t.Errorf("expected content in stdout, got: %q", out)
		}
	})

	t.Run("file input to file output", func(t *testing.T) {
		dst := filepath.Join(t.TempDir(), "out.md")
		captureStdout(t, func() {
			if err := run([]string{"-i", input, "-o", dst}); err != nil {
				t.Fatalf("unexpected error: %v", err)
			}
		})
		content, _ := os.ReadFile(dst)
		if !strings.Contains(string(content), "hello") {
			t.Errorf("unexpected content: %q", string(content))
		}
	})

	t.Run("dir input to dir output", func(t *testing.T) {
		dir := t.TempDir()
		os.WriteFile(filepath.Join(dir, "test.md"), []byte("content\r\n"), 0644)
		outDir := filepath.Join(t.TempDir(), "out")
		captureStdout(t, func() {
			if err := run([]string{"-i", dir, "-o", outDir}); err != nil {
				t.Fatalf("unexpected error: %v", err)
			}
		})
	})

	t.Run("error on dir input without output", func(t *testing.T) {
		dir := t.TempDir()
		if err := run([]string{"-i", dir}); err == nil {
			t.Error("expected error, got nil")
		}
	})

	t.Run("error on dir input with file output", func(t *testing.T) {
		dir := t.TempDir()
		f := writeTempFile(t, "")
		if err := run([]string{"-i", dir, "-o", f}); err == nil {
			t.Error("expected error, got nil")
		}
	})
}
