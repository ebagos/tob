# Suggested Commands

## Run
```bash
go run main.go
```
Converts all `.md` files in `./input_md/` and writes results to `./obsidian_ready/`.

## Build
```bash
go build -o tob .
./tob
```

## Test
```bash
go test ./...
```
(No tests currently exist in the project.)

## Format
```bash
go fmt ./...
# or
gofmt -w .
```

## Lint / Vet
```bash
go vet ./...
```

## Git hooks
- `pre-commit`: runs `git secrets --pre_commit_hook` (git-secrets must be installed)

## Utility commands (Linux/WSL2)
```bash
ls, find, grep, cd, cat, git
```
