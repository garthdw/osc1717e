# Rust coding guidelines

- Prioritize code correctness and clarity. Speed and efficiency are secondary priorities unless otherwise specified.
- Do not write organizational or comments that summarize the code. Comments should only be written in order to explain "why" the code is written in some way in the case there is a reason that is tricky / non-obvious.
- Prefer implementing functionality in existing files unless it is a new logical component. Avoid creating many small files.
- Avoid using functions that panic like `unwrap()`, instead use mechanisms like `?` to propagate errors.
- Be careful with operations like indexing which may panic if the indexes are out of bounds.
- Never silently discard errors with `let _ =` on fallible operations. Always handle errors appropriately:
  - Propagate errors with `?` when the calling function should handle them
  - Use `.log_err()` or similar when you need to ignore errors but want visibility
  - Use explicit error handling with `match` or `if let Err(...)` when you need custom logic
- Never create files with `mod.rs` paths - prefer `src/some_module.rs` instead of `src/some_module/mod.rs`.
- When creating new crates, prefer specifying the library root path in `Cargo.toml` using `[lib] path = "...rs"` instead of the default `lib.rs`, to maintain consistent and descriptive naming (e.g., `main.rs`).
- Avoid creative additions unless explicitly requested

# Project workflow

- Decisions and follow-ups are recorded on GitHub issues, not in agent memory.
- How-tos and conventions belong in this file or `docs/`, never only in an agent's memory.
- Never rewrite pushed history or move a pushed tag: programs depend on this crate by tag.
- `main` only takes signed commits through a pull request, once the `test` check passes.
- Pin GitHub Actions by commit SHA, with the version in a comment.

# Project

osc1717e extends [OSC 1717](https://github.com/stefanhaller/diff-line-metadata-spec), Stefan Haller's protocol by which a diff renderer says what each row of its output shows. `docs/extensions.md` defines the records we add, and the `osc1717e` crate reads and writes the spec's records and ours.

- The spec isn't ours. Follow it for the handshake, framing, placement and its own records, and never present an addition as part of it. Link to it rather than restating it.
- `docs/extensions.md` and the crate change together, in one commit.
- Renderers and hosts are released separately, so a change must leave existing records meaning what they do. Hosts ignore types they don't know, so a new one is safe to add, if the spec doesn't use its letter.
- Reading and writing agree: whatever `parse` accepts in canonical form, `Display` writes back unchanged. Add each new kind to `writes_what_it_parses`.
- The crate stays pure, with no I/O and no dependencies outside tests. Running renderers, emulating a terminal and staging belong to the programs that use it.
- Add dev-dependencies with `cargo add` at their latest version.

## Commands

```sh
cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test
```

To release, bump `version` in `Cargo.toml` and the tag in `README.md`, then push a `vX.Y.Z` tag.
