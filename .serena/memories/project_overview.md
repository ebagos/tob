# Project Overview: tob

## Purpose
`tob` is a Go CLI tool that converts Markdown files into Obsidian-ready format.

It reads `.md` files from `./input_md/` and writes cleaned versions to `./obsidian_ready/`.

### Transformations applied:
1. Normalize line endings to LF (`\n`)
2. Collapse 3+ consecutive blank lines into a single blank line
3. Strip trailing whitespace from each line

## Tech Stack
- Language: Go (go 1.26.2)
- Module name: `tob`
- No external dependencies (stdlib only)

## Codebase Structure
```
tob/
├── main.go              # Single-file application (main + convertFile)
├── go.mod               # Go module definition
├── input_md/            # Input directory for Markdown files
├── obsidian_ready/      # Output directory for converted files
├── .serena/             # Serena MCP configuration
└── .claude/             # Claude Code configuration
```

## Code Style & Conventions
- Standard Go conventions (gofmt style)
- Japanese comments in source code
- Simple, functional style — no external packages
- Single-file layout (no packages beyond `main`)
