# Extensions to OSC 1717

These add to [Diff Line Metadata over OSC 1717](https://github.com/stefanhaller/diff-line-metadata-spec/blob/main/diff-line-metadata-osc-1717.md) (v1), by Stefan Haller, and are not part of it. Everything it says about the handshake, framing, placement and the line records `c`, `a`, `d`, `f` and `h` holds here unchanged.

The spec describes a row by the lines it shows. A renderer that understands the code it draws has rows that stand for more than that: one row for an edited line's old and new text, or a function folded to its name. The records here describe those.

## Compatibility

The records have version `1` and the spec's five fields, with types it doesn't define. It has a host ignore such a type (§5.1), so a host that only knows the spec still acts on the rows that carry line records. The handshake and `OSC1717` don't say whether either side knows these records.

## Records

| Kind | Payload | Meaning |
| --- | --- | --- |
| span `e` | `1;e;<new-start>-<new-end>;<old-start>-<old-end>;<file>` | A row standing for a range of change lines: the new file's, for additions, and the old file's, for deletions. Either range may be empty, not both; starts are 1-based and no greater than their end. |
| entity `s` | `1;s;<unit>;<entity-id>;<file>` | The entity (a function, a class) and its change unit that the row belongs to. `<unit>` is 1-based and empty for a row outside every unit, such as the entity's header. `<entity-id>` is the renderer's own name for the entity, percent-encoded. |
| breadcrumb `b` | `1;b;<entity-id>;<breadcrumb>;<file>` | On the row heading an entity: how to name it, such as `Cart › addItem`. Both are percent-encoded. |

- Percent-encoding writes `%`, `;` and every byte outside printable ASCII as `%XX`.
- An `s` record names no diff line itself: it is applied to the row's line and span records for the same file. A row with an `s` record and neither of those is a context row of its unit or entity.
- A row's entity is named by the `b` record with the same id and file at or above it.
- A span counts as a line record when a host decides whether to read a rendering by its records or to parse its text.

## Paths with control characters

The spec writes the file as it is, so a control character in its name could end the sequence early and leave the rest to the terminal. This crate writes no record for such a file, which leaves its rows standing for no diff line.
