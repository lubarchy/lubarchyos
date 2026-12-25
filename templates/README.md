# Lubarchy Project Templates

`lubarchy-new.sh` scaffolds projects and themes wired to the local `lubarchy-core` HTTP IPC endpoint (`http://127.0.0.1:7777`).

## Usage

```bash
./templates/lubarchy-new.sh <rust|nestjs|next|dotnet|theme> <name> [--output-dir <dir>] [--dry-run] [--offline]
```

Backwards-compatible short form:

```bash
./templates/lubarchy-new.sh <type> <name>
```

### Flags

| Flag | Description |
| --- | --- |
| `--output-dir <dir>` | Parent directory for the generated project or theme. Defaults to `.` for code projects and `$HOME/.config/lubarchy/themes` for `theme`. |
| `--dry-run` | Print planned target directory, commands, and files without writing anything to disk. |
| `--offline` | Scaffold strictly from the local template files without invoking `mise`, `npx`, or `dotnet`. |
| `-h`, `--help` | Show usage help and exit. |

### Name Validation

`<name>` must match `^[a-zA-Z0-9][a-zA-Z0-9._-]*$` and cannot contain `..`, slashes, or spaces. For `theme`, the reserved name `active` is rejected.

## Templates

| Template | Files | Core Endpoint Variable | SDK Reference | Offline Behavior |
| --- | --- | --- | --- | --- |
| `rust` | `Cargo.toml`, `src/main.rs`, `.env.example`, `.gitignore` | `LUBARCHY_CORE_URL` | `lubarchy-sdk` | Always offline (no network calls). |
| `nestjs` | `.env.example`, `src/lubarchy.config.ts`, `README.md` | `LUBARCHY_CORE_URL` | `@lubarchy/sdk` | Copies overlay files only; skips `mise` / `npx`. |
| `next` | `.env.example`, `src/lib/lubarchy.config.ts`, `README.md` | `NEXT_PUBLIC_LUBARCHY_CORE_URL` | `@lubarchy/sdk` | Copies overlay files only; skips `mise` / `npx`. |
| `dotnet` | `.env.example`, `LubarchyConfig.cs`, `appsettings.Lubarchy.json`, `README.md` | `LUBARCHY_CORE_URL` | `Lubarchy.Sdk` | Copies overlay files only; skips `mise` / `dotnet`. |
| `theme` | `colors.toml`, `theme.json` | — | — | Always offline (Phase 2 theme schema). |

## Normal vs Offline Mode

- `rust` and `theme` always render strictly from local files under `templates/rust/` and `templates/theme/`.
- `nestjs`, `next`, and `dotnet`:
  - With `--offline`, only the Lubarchy overlay files under `templates/{nestjs,next,dotnet}/` are written.
  - Without `--offline`, `lubarchy-new.sh` invokes `mise` with the upstream generator (`@nestjs/cli`, `create-next-app@latest`, or `dotnet new webapi`) when `mise` is installed, then applies the Lubarchy overlay files on top. If `mise` is unavailable, it prints a warning and applies the local overlays directly.

## Theme Schema

Generated themes under `templates/theme/` include both `colors.toml` and `theme.json` with `name`, `mode`, and all 13 palette tokens:

`background`, `surface`, `foreground`, `muted`, `selection`, `accent`, `accent_alt`, `red`, `green`, `yellow`, `blue`, `magenta`, `cyan`.

Apply a theme installed in `$HOME/.config/lubarchy/themes/<name>/` with `lubarchy-theme-set <name>` or via the `lubarchy-core` theme endpoint.
