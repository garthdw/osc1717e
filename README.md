# OSC 1717

A diff renderer lays a diff out its own way, so a program showing its output can't tell from the text which line of which file a row shows. With OSC 1717 the renderer says so, in escape sequences that terminals ignore. The program can then stage, open or select what a row stands for, however it is drawn.

- [docs/protocol.md](docs/protocol.md) defines the protocol.
- The `osc1717` crate reads and writes its records, with no dependencies.

```toml
[dependencies]
osc1717 = { git = "https://github.com/garthdw/osc1717", tag = "v0.1.0" }
```

A renderer prints the handshake, then records ahead of the rows they describe:

```rust
use osc1717::{Line, LineKind, Record};

if std::env::var(osc1717::ENV_VAR).is_ok_and(|value| value == osc1717::ENV_VALUE) {
    print!("{}", osc1717::HANDSHAKE);
}
let record = Record::Line(Line {
    kind: LineKind::Added,
    new_line: Some(3),
    old_line: None,
    path: "src/cart.ts".to_owned(),
});
println!("{}+ const total = 0;", record.escape_sequence());
```

A program that has a terminal emulator hand it unknown OSC sequences strips `osc1717::PREFIX` and gives the rest to `osc1717::parse`. One that only has the text can use `osc1717::records`.

## Licence

MIT; see [LICENSE](LICENSE).
