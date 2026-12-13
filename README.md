# osc1717e

[OSC 1717](https://github.com/stefanhaller/diff-line-metadata-spec), by Stefan Haller, lets a diff renderer such as [delta](https://github.com/dandavison/delta) say which line of a diff each row of its output shows, in escape sequences that terminals ignore. A program showing that output, such as [lazygit](https://github.com/jesseduffield/lazygit), can then stage or open the line a row stands for, however it is drawn.

This is OSC 1717 **extended**, for renderers that draw a diff by function and class rather than line by line. It is not the official home of the protocol, and the additions are not part of its spec.

## What it adds

The [spec](https://github.com/stefanhaller/diff-line-metadata-spec/blob/main/diff-line-metadata-osc-1717.md) has a record for each line of the diff (`c` context, `a` added, `d` deleted) and for file and hunk headers (`f`, `h`). These come on top of them, defined in [docs/extensions.md](docs/extensions.md):

| Record | Says | So that a host can |
| --- | --- | --- |
| `e` span | The row stands for a range of changed lines, such as an edited line drawn once, or a folded function | Stage all of them from that one row |
| `s` entity | Which function or class, and which change within it, the row belongs to | Stage a whole function, or one change in it |
| `b` breadcrumb | What to call that entity, such as `Cart › addItem` | Name it in its own interface |

The escape code, version and handshake are the spec's. It has hosts ignore the kinds of record they don't know, so one that only reads the spec's still works with the rest.

## The crate

`osc1717e` reads and writes the spec's records and these, with no dependencies.

```toml
[dependencies]
osc1717e = { git = "https://github.com/garthdw/osc1717e", tag = "v0.2.0" }
```

A renderer prints the handshake, then records ahead of the rows they describe:

```rust
use osc1717e::{Line, LineKind, Record};

if std::env::var(osc1717e::ENV_VAR).is_ok_and(|versions| osc1717e::is_requested_by(&versions)) {
    print!("{}", osc1717e::HANDSHAKE);
    let record = Record::Line(Line {
        kind: LineKind::Added,
        new_line: Some(3),
        old_line: None,
        path: "src/cart.ts".to_owned(),
    });
    println!("{}+ const total = 0;", record.escape_sequence());
}
```

A host whose terminal emulator hands it unknown OSC sequences strips `osc1717e::PREFIX` and gives the rest to `osc1717e::parse`. One that only has the text can use `osc1717e::records`.

## Licence

MIT; see [LICENSE](LICENSE). The crate's parser derives from lazygit's, which is MIT-licensed, Copyright (c) 2018 Jesse Duffield. The OSC 1717 spec is [CC0](https://github.com/stefanhaller/diff-line-metadata-spec/blob/main/LICENSE), in the public domain.
