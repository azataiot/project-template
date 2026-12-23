# project-template

One or two sentences: what this project is and who uses it.

The repo is a bun workspace for TypeScript and a Cargo workspace for Rust. Use
[just](https://github.com/casey/just) for everyday commands.

## Start from this template

Do these steps in the repository that you made from the template. Then delete
this section.

1. Set the title and the first paragraph of this file.
2. Set `name` in `ag.toml`, then run `ag init`. ag links the project rules to
   `AGENTS.md`, and git does not track the link.
3. Replace `packages/example` and `crates/example` with the first package and
   the first crate. Then run `bun install` and `cargo check` to update the
   lockfiles.
4. For a project in one language, delete the other half:
   - No Rust: `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `crates/`, the
     `cargo` lines and `rust-*` recipes in `justfile`.
   - No TypeScript: `package.json`, `bun.lock`, `bunfig.toml`, `turbo.json`,
     `biome.json`, `packages/`, and the `bun` recipes in `justfile`.
5. Check that `LICENSE` is the license that you want.

## Layout

| Path | Role |
|---|---|
| `apps/` | Runnable products |
| `packages/` | Shared JavaScript and TypeScript packages |
| `crates/` | Rust crates |
| `docs/` | Project documentation |
| `ag.toml` | The project name in the [ag](https://github.com/azataiot/ag) store |

Each member uses its own `src/` inside its folder. Do not put code under `src/`
at the repository root.

## Requirements

- bun 1.3 or newer
- [just](https://github.com/casey/just)
- [ag](https://github.com/azataiot/ag), for the agent rules, docs, and secrets
- rustup (the toolchain comes from `rust-toolchain.toml`)

## Recipes

| Recipe | What it does |
|---|---|
| `just install` | Install the dependencies from the lockfiles |
| `just dev` | Start the apps in dev mode |
| `just build` | Production build |
| `just preview` | Production build, then serve it on this machine |
| `just preview-lan` | The same, open to the local network |
| `just lint` | Biome check |
| `just format` | Format TypeScript, JSON, CSS, and Rust |
| `just typecheck` | TypeScript `tsc --noEmit` |
| `just test` | TypeScript tests |
| `just rust-check` | `cargo fmt --check` and `cargo clippy` with warnings as errors |
| `just rust-test` | Rust tests |
| `just check` | Every check above except the build |
| `just pull` | Fast-forward the current branch to `origin/main` |

`just preview` and `just preview-lan` run the `preview` and `preview:lan` scripts
of each app. An app sets the server and the port in its own `package.json`. For
example, a Next.js app has these scripts:

```json
"preview": "next start --hostname 127.0.0.1 --port 3000",
"preview:lan": "next start --hostname 0.0.0.0 --port 3000"
```

## Lint and format

JavaScript, TypeScript, JSON, and CSS use [Biome](https://biomejs.dev/). One
config lives at the repo root: `biome.json`. Do not add ESLint or Prettier. Do
not add per-app copies of those tools.
