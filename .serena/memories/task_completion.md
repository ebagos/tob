# Task Completion Checklist

When finishing a coding task in this project, do the following:

1. **Format** the code:
   ```bash
   go fmt ./...
   ```

2. **Vet** for static issues:
   ```bash
   go vet ./...
   ```

3. **Test** (if tests exist):
   ```bash
   go test ./...
   ```

4. **Run** to verify the conversion works end-to-end:
   ```bash
   go run main.go
   ```
   Check that files appear correctly in `./obsidian_ready/`.

5. **Commit** — git-secrets pre-commit hook runs automatically on `git commit`.
