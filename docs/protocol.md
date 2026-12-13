# The protocol

A **renderer** prints a diff; a **viewer** runs it and shows what it prints. The renderer describes its rows with OSC sequences, which terminals that don't know them ignore.

## Framing

```
ESC ] 1717 ; <payload> BEL
ESC ] 1717 ; <payload> ESC \
```

A viewer sets `OSC1717=V1` in the environment of every renderer it runs; a renderer only emits records when that is set.

**Handshake.** A payload with no `;`, just a version such as `1`, says that the renderer speaks the protocol. It is attached to no row. A renderer prints it first, whatever the diff and even when there is none, so that a viewer can find out by running it on empty input.

## Attaching records to rows

- A record applies to every cell written after it, up to the end of the line. It is never closed.
- A record followed by another before any cell is written is an orphan. It still belongs to the row: each orphan, and a record left unused at the end of a line, is kept as a record of that row. This is how one row carries several records, such as a side-by-side row with a deletion and the addition replacing it, or a file header followed by a hunk header.
- A row's records are its distinct records, left to right.
- A line that the viewer wraps is one row, however many it takes on screen.

## Records

Fields are separated by `;`, and the payload is split into at most five fields, so the file, always last, may contain `;`. The version is always `1`. Paths are relative to the repo root.

| Kind | Payload | Meaning |
| --- | --- | --- |
| line | `1;<type>;<new>;<old>;<file>` | `<type>` is `c` context, `a` added, `d` deleted, `f` file header or `h` hunk header. `<new>` is the new file's line, empty only for `f`. `<old>` is the old file's line, which `d` needs and `c` may have. |
| span `e` | `1;e;<new-start>-<new-end>;<old-start>-<old-end>;<file>` | A row standing for a range of change lines. Either range may be empty, not both; starts are 1-based and no greater than their end. |
| entity `s` | `1;s;<unit>;<entity-id>;<file>` | The entity (a function, a class) and its change unit that the row belongs to. `<unit>` is 1-based and empty for a row outside every unit, such as the entity's header. `<entity-id>` is percent-encoded. |
| breadcrumb `b` | `1;b;<entity-id>;<breadcrumb>;<file>` | On the row heading an entity: how to name it, such as `Cart › addItem`. Both are percent-encoded. |

- The `<new>` of a `d` record is the new file's line the deletion sits before, as counting through git's hunk gives it, and 0 in a deleted file.
- Percent-encoding writes `%`, `;` and every byte outside printable ASCII as `%XX`.
- The file is written as it is, so a file whose name has a control character, which could end the sequence, can't be described: its rows get no records.
- An `s` record names no diff line itself: it is applied to the row's line records for the same file. A row with an `s` record and no line record is a context row of its unit or entity.
- A row's entity is named by the `b` record with the same id and file at or above it.
- Records of unknown version or shape are ignored.

## All or nothing

If any row of a rendering carries a valid line or span record, the whole rendering is read from records, and a row without one stands for no diff line. If no row does, the viewer may read the text as a unified diff instead, which is what git and filters that don't speak the protocol print.
