# PumpkinMC Plugin Template

A minimal Rust starter for [Pumpkin](https://github.com/Pumpkin-MC/Pumpkin) server plugins. It builds to a single `.wasm` file you can upload or drop into a server.

Built on [`pumpkin-plugin-api`](https://crates.io/crates/pumpkin-plugin-api) 0.3.0, targeting `wasm32-wasip3` (WebAssembly component model).

## Compatibility

| Minecraft | Pumpkin | Plugin API | Rust target | Template branch |
|---|---|---|---|---|
| 26.4 / 26.4.1 | 0.3.0, 0.3.1 | 0.3.0 | `wasm32-wasip3` | `26.4` |
| 26.3 | 0.2.x | 0.2.1 | `wasm32-wasip2` | `26.3` |

Builds are not interchangeable: a 26.4 server refuses a plugin built for 26.3, so plugins must be ported and rebuilt. See [Porting from 26.3](#porting-from-263).

## Quick start

```bash
rustup target add wasm32-wasip3   # once
scripts/build.sh                  # → dist/my_plugin.wasm
```

Copy `dist/<name>.wasm` into your server's `plugins/` folder, or upload it to the Pumpkin marketplace.

## Make it yours

1. In `Cargo.toml`, set `name`, `version`, `authors` and `description`. This is the only place to set them: the plugin reads them at compile time. Use `snake_case` for `name`, because it also becomes the plugin id, the permission namespace (`name:...`) and the `.wasm` filename.
2. Edit or replace the examples:
   - `src/commands.rs`: `/hello [name]` (alias `/hi`), with a registered permission.
   - `src/events.rs`: a custom yellow join message.
3. Run `scripts/build.sh`.

## Layout

```
Cargo.toml            plugin identity + size-optimized release profile
.cargo/config.toml    makes every cargo command target wasm32-wasip3
rust-toolchain.toml   pins stable + the wasm target, so rustup sets it up automatically
src/lib.rs            entry point: metadata, on_load / on_unload
src/commands.rs       slash commands
src/events.rs         event listeners
scripts/build.sh      release build → dist/<name>.wasm  (--debug for a fast build)
.github/workflows/    CI: fmt + clippy + build; attaches .wasm to releases on v* tags
AGENTS.md             API cheat sheet and conventions for AI assistants
```

## Commands

| Task | Command |
|---|---|
| Build an uploadable `.wasm` | `scripts/build.sh` |
| Type-check quickly | `cargo check` |
| Lint | `cargo clippy -- -D warnings` |
| Format | `cargo fmt` |
| Publish a release | `git tag v0.1.0 && git push --tags` (CI attaches the `.wasm`) |

## Porting from 26.3

1. In `Cargo.toml`, use `pumpkin-plugin-api = "0.3.0"`.
2. Change `wasm32-wasip2` to `wasm32-wasip3` in `.cargo/config.toml`, `rust-toolchain.toml`, `scripts/build.sh` and CI. A `wasip2` build still compiles, but the server refuses to load it.
3. Make `on_load`, `on_unload`, `handle_ipc_message` and every command and event `handle` an `async fn`.
4. Event handlers take `EventRef<'_, E>` and return nothing. Read with `event.get()`, change with `event.update(|e| ..)` or `event.set(e)`.
5. `register_event_handler` returns an id instead of a `Result`, so drop the `?`. `register_command` takes an owned `String` and needs `.await`.
6. Scheduler closures return a future: `|server| async move { .. }`.
7. Add `.await` where the compiler asks for it. Many host functions are now async, and most take owned arguments.

## Notes

- **Permissions:** host capabilities (files, network, env) must be listed in `PluginMetadata.permissions`, using the constants in `pumpkin_plugin_api::permissions`. Server owners approve them.
- **Persistent data:** request `FS_READ_DATA` / `FS_WRITE_DATA`, then use `std::fs` under `context.get_data_folder()`.
- **Signing:** builds are unsigned. Pumpkin loads unsigned plugins by default (`allow_unsigned = true`); the marketplace handles signing.
- **Logging:** `tracing::info!` / `warn!` / `error!` print to the server console.
- **API docs:** <https://docs.rs/pumpkin-plugin-api>. To upgrade, bump the version in `Cargo.toml`, rebuild, and load the result on a server: a clean build does not prove that the server accepts it.
