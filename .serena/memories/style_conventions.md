# Style & Conventions

## Go style
- Follow standard Go formatting (`gofmt`)
- Use `go vet` to catch common issues
- No external dependencies — use stdlib only (unless a compelling reason arises)

## Comments
- Comments in the source are written in **Japanese**
- Keep comments concise; explain *why*, not *what*

## File organization
- Currently a single-file project (`main.go`)
- If the project grows, follow standard Go package layout

## Naming
- Functions: `camelCase` (Go standard)
- Variables: `camelCase`
- Constants: `UPPER_SNAKE_CASE` or `camelCase` depending on scope

## Error handling
- Use `fmt.Printf` for top-level error reporting (current pattern)
- Return errors from helper functions; handle at the call site in `main`
