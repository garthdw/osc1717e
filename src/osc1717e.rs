//! The records a diff renderer adds to its output, as `ESC ] 1717 ; <payload> BEL`, to say what
//! each row shows: those of the [OSC 1717 spec](https://github.com/stefanhaller/diff-line-metadata-spec),
//! and the spans, entities and breadcrumbs of `docs/extensions.md`.

use std::fmt;
use std::ops::RangeInclusive;

/// The environment variable in which a host lists the versions it reads, asking for records.
pub const ENV_VAR: &str = "OSC1717";
/// What a host that reads these records sets [`ENV_VAR`] to.
pub const ENV_VALUE: &str = "V1";

/// What a renderer asked for records prints first, whatever the diff.
pub const HANDSHAKE: &str = "\x1b]1717;1\x07";

/// What an OSC sequence's content starts with, ahead of the payload, when it is a record.
pub const PREFIX: &str = "1717;";

const OPENING: &str = "\x1b]1717;";

/// What one OSC 1717 payload says about the row it is on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Record {
    Line(Line),
    Span(Span),
    Entity(Entity),
    Breadcrumb(Breadcrumb),
}

/// The row shows one line of the diff.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    pub kind: LineKind,
    /// The new file's line; `None` only for a file header. A deletion has the new file's line it
    /// sits before, and a whole-file deletion 0.
    pub new_line: Option<u32>,
    /// The old file's line, which a deletion needs.
    pub old_line: Option<u32>,
    pub path: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LineKind {
    Context,
    Added,
    Deleted,
    FileHeader,
    HunkHeader,
}

/// The row stands for every change line in its ranges: additions by the new file's lines,
/// deletions by the old file's. At least one range is present.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Span {
    pub new_lines: Option<RangeInclusive<u32>>,
    pub old_lines: Option<RangeInclusive<u32>>,
    pub path: String,
}

/// The entity (a function, a class) and change unit the row belongs to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entity {
    /// 1-based; `None` for a row outside every unit, such as the entity's header.
    pub unit: Option<u32>,
    pub id: String,
    pub path: String,
}

/// How to name the entity the row heads, such as `Cart › addItem`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Breadcrumb {
    pub id: String,
    pub breadcrumb: String,
    pub path: String,
}

impl Record {
    /// The record as a renderer prints it, ahead of the row it describes. Empty if the path has
    /// a control character, which could end the sequence early and leave the rest to the terminal.
    pub fn escape_sequence(&self) -> String {
        if self.path().contains(char::is_control) {
            return String::new();
        }
        format!("{OPENING}{self}\x07")
    }

    pub fn path(&self) -> &str {
        match self {
            Record::Line(Line { path, .. })
            | Record::Span(Span { path, .. })
            | Record::Entity(Entity { path, .. })
            | Record::Breadcrumb(Breadcrumb { path, .. }) => path,
        }
    }
}

/// The payload [`parse`] reads.
impl fmt::Display for Record {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (kind, first, second) = match self {
            Record::Line(line) => (
                match line.kind {
                    LineKind::Context => "c",
                    LineKind::Added => "a",
                    LineKind::Deleted => "d",
                    LineKind::FileHeader => "f",
                    LineKind::HunkHeader => "h",
                },
                number_field(line.new_line),
                number_field(line.old_line),
            ),
            Record::Span(span) => (
                "e",
                range_field(span.new_lines.as_ref()),
                range_field(span.old_lines.as_ref()),
            ),
            Record::Entity(entity) => ("s", number_field(entity.unit), percent_encode(&entity.id)),
            Record::Breadcrumb(breadcrumb) => (
                "b",
                percent_encode(&breadcrumb.id),
                percent_encode(&breadcrumb.breadcrumb),
            ),
        };
        write!(formatter, "1;{kind};{first};{second};{}", self.path())
    }
}

/// Whether a host that set [`ENV_VAR`] to `versions` reads these records.
pub fn is_requested_by(versions: &str) -> bool {
    versions.split(',').any(|version| version == ENV_VALUE)
}

/// Whether a renderer's output has a handshake or record in it, of any version.
pub fn is_spoken_in(output: &[u8]) -> bool {
    output
        .windows(OPENING.len())
        .any(|window| window == OPENING.as_bytes())
}

/// The records in `output`, in order, leaving out what [`parse`] doesn't understand.
pub fn records(output: &str) -> impl Iterator<Item = Record> {
    output.split(OPENING).skip(1).filter_map(|rest| {
        let end = rest.find(['\x07', '\x1b'])?;
        parse(rest.get(..end)?)
    })
}

/// Parses a payload, the text after [`PREFIX`]. A payload of another version or shape, and the
/// version-only handshake, give `None`: they say nothing about the row.
pub fn parse(payload: &str) -> Option<Record> {
    // The path comes last and may itself contain ';'.
    let mut fields = payload.splitn(5, ';');
    let [version, kind, first, second, path] = std::array::from_fn(|_| fields.next());
    let (kind, first, second, path) = (kind?, first?, second?, path?.to_owned());
    if version? != "1" {
        return None;
    }
    match kind {
        "e" => {
            let new_lines = range(first)?;
            let old_lines = range(second)?;
            if new_lines.is_none() && old_lines.is_none() {
                return None;
            }
            Some(Record::Span(Span {
                new_lines,
                old_lines,
                path,
            }))
        }
        "s" => {
            let unit = optional_number(first)?;
            if unit == Some(0) || second.is_empty() {
                return None;
            }
            Some(Record::Entity(Entity {
                unit,
                id: percent_decode(second)?,
                path,
            }))
        }
        "b" => {
            if first.is_empty() || second.is_empty() {
                return None;
            }
            Some(Record::Breadcrumb(Breadcrumb {
                id: percent_decode(first)?,
                breadcrumb: percent_decode(second)?,
                path,
            }))
        }
        _ => {
            let kind = match kind {
                "c" => LineKind::Context,
                "a" => LineKind::Added,
                "d" => LineKind::Deleted,
                "f" => LineKind::FileHeader,
                "h" => LineKind::HunkHeader,
                _ => return None,
            };
            let new_line = optional_number(first)?;
            // Only a file header has no line; on another kind, acting on a line we don't have
            // would stage the wrong one.
            if new_line.is_none() && kind != LineKind::FileHeader {
                return None;
            }
            Some(Record::Line(Line {
                kind,
                new_line,
                old_line: optional_number(second)?,
                path,
            }))
        }
    }
}

fn number_field(number: Option<u32>) -> String {
    number.map_or_else(String::new, |number| number.to_string())
}

fn range_field(range: Option<&RangeInclusive<u32>>) -> String {
    range.map_or_else(String::new, |range| {
        format!("{}-{}", range.start(), range.end())
    })
}

/// Escapes `%`, `;` and anything that is not printable ASCII.
fn percent_encode(text: &str) -> String {
    text.bytes()
        .map(|byte| match byte {
            b' '..=b'~' if !matches!(byte, b'%' | b';') => char::from(byte).to_string(),
            _ => format!("%{byte:02X}"),
        })
        .collect()
}

/// `None` for a malformed field, `Some(None)` for an empty one.
fn optional_number(field: &str) -> Option<Option<u32>> {
    if field.is_empty() {
        return Some(None);
    }
    field.parse().ok().map(Some)
}

fn range(field: &str) -> Option<Option<RangeInclusive<u32>>> {
    if field.is_empty() {
        return Some(None);
    }
    let (start, end) = field.split_once('-')?;
    let (start, end): (u32, u32) = (start.parse().ok()?, end.parse().ok()?);
    (0 < start && start <= end).then_some(Some(start..=end))
}

/// Decodes `%XX` escapes, rejecting a malformed one or text that isn't UTF-8 once decoded.
fn percent_decode(text: &str) -> Option<String> {
    let mut bytes = Vec::with_capacity(text.len());
    let mut rest = text.as_bytes();
    while let Some((&byte, tail)) = rest.split_first() {
        if byte == b'%' {
            let hex = std::str::from_utf8(tail.get(..2)?).ok()?;
            // `from_str_radix` also takes a sign.
            if hex.starts_with('+') {
                return None;
            }
            bytes.push(u8::from_str_radix(hex, 16).ok()?);
            rest = tail.get(2..)?;
        } else {
            bytes.push(byte);
            rest = tail;
        }
    }
    String::from_utf8(bytes).ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    fn line(
        kind: LineKind,
        new_line: Option<u32>,
        old_line: Option<u32>,
        path: &str,
    ) -> Option<Record> {
        Some(Record::Line(Line {
            kind,
            new_line,
            old_line,
            path: path.to_owned(),
        }))
    }

    fn span(
        new_lines: Option<RangeInclusive<u32>>,
        old_lines: Option<RangeInclusive<u32>>,
    ) -> Option<Record> {
        Some(Record::Span(Span {
            new_lines,
            old_lines,
            path: "foo.txt".to_owned(),
        }))
    }

    fn entity(unit: Option<u32>, id: &str, path: &str) -> Option<Record> {
        Some(Record::Entity(Entity {
            unit,
            id: id.to_owned(),
            path: path.to_owned(),
        }))
    }

    fn breadcrumb(id: &str, breadcrumb: &str, path: &str) -> Option<Record> {
        Some(Record::Breadcrumb(Breadcrumb {
            id: id.to_owned(),
            breadcrumb: breadcrumb.to_owned(),
            path: path.to_owned(),
        }))
    }

    #[test]
    fn lines() {
        use LineKind::*;
        let scenarios = [
            (
                "context",
                "1;c;1;;foo.txt",
                line(Context, Some(1), None, "foo.txt"),
            ),
            (
                "added",
                "1;a;3;;foo.txt",
                line(Added, Some(3), None, "foo.txt"),
            ),
            // Two consecutive deletions share the new file's line and differ in the old file's.
            (
                "first deletion",
                "1;d;2;2;foo.txt",
                line(Deleted, Some(2), Some(2), "foo.txt"),
            ),
            (
                "second deletion",
                "1;d;2;3;foo.txt",
                line(Deleted, Some(2), Some(3), "foo.txt"),
            ),
            (
                "deleted file",
                "1;d;0;1;gone.txt",
                line(Deleted, Some(0), Some(1), "gone.txt"),
            ),
            (
                "path with semicolon",
                "1;c;5;;weird;name.txt",
                line(Context, Some(5), None, "weird;name.txt"),
            ),
            // Kept as written; resolving it is the caller's.
            (
                "absolute path",
                "1;a;7;;/abs/foo.txt",
                line(Added, Some(7), None, "/abs/foo.txt"),
            ),
            (
                "file header",
                "1;f;;;foo.txt",
                line(FileHeader, None, None, "foo.txt"),
            ),
            (
                "hunk header",
                "1;h;10;;foo.txt",
                line(HunkHeader, Some(10), None, "foo.txt"),
            ),
            (
                "hunk header of a deleted file",
                "1;h;0;;gone.txt",
                line(HunkHeader, Some(0), None, "gone.txt"),
            ),
            // A file header needs no line, but one that has it anyway is taken at its word.
            (
                "file header with a line",
                "1;f;10;;foo.txt",
                line(FileHeader, Some(10), None, "foo.txt"),
            ),
            ("unknown version", "2;c;1;;foo.txt", None),
            ("unknown kind", "1;x;1;;foo.txt", None),
            ("too few fields", "1;c;1", None),
            ("non-numeric new line", "1;c;x;;foo.txt", None),
            ("non-numeric old line", "1;d;2;y;foo.txt", None),
            ("no new line on a content line", "1;c;;;foo.txt", None),
            ("no new line on a hunk header", "1;h;;;foo.txt", None),
            ("handshake", "1", None),
        ];
        for (name, payload, expected) in scenarios {
            assert_eq!(parse(payload), expected, "{name}");
        }
    }

    #[test]
    fn spans() {
        let scenarios = [
            (
                "both sides",
                "1;e;4-8;3-6;foo.txt",
                span(Some(4..=8), Some(3..=6)),
            ),
            (
                "an added entity",
                "1;e;4-8;;foo.txt",
                span(Some(4..=8), None),
            ),
            (
                "a deleted entity",
                "1;e;;3-6;foo.txt",
                span(None, Some(3..=6)),
            ),
            ("nothing", "1;e;;;foo.txt", None),
            ("no end", "1;e;4;;foo.txt", None),
            ("ending before it starts", "1;e;8-4;;foo.txt", None),
            ("starting at zero", "1;e;0-4;;foo.txt", None),
        ];
        for (name, payload, expected) in scenarios {
            assert_eq!(parse(payload), expected, "{name}");
        }
    }

    #[test]
    fn entities() {
        let cart = "src/cart.ts::class::Cart::addItem";
        let scenarios = [
            (
                "a row of a unit",
                "1;s;2;src/cart.ts::class::Cart::addItem;src/cart.ts",
                entity(Some(2), cart, "src/cart.ts"),
            ),
            (
                "a row outside every unit",
                "1;s;;src/cart.ts::function::total;src/cart.ts",
                entity(None, "src/cart.ts::function::total", "src/cart.ts"),
            ),
            (
                "the id is percent-decoded",
                "1;s;;a.ts::function::f%3Bx%25%C3%A9;a.ts",
                entity(None, "a.ts::function::f;x%\u{e9}", "a.ts"),
            ),
            (
                "a path containing a semicolon",
                "1;s;1;a.ts::function::f;dir;a.ts",
                entity(Some(1), "a.ts::function::f", "dir;a.ts"),
            ),
            ("a unit of zero", "1;s;0;a.ts::function::f;a.ts", None),
            (
                "a unit that is no number",
                "1;s;x;a.ts::function::f;a.ts",
                None,
            ),
            ("no entity", "1;s;1;;a.ts", None),
            ("a malformed escape", "1;s;;a%zz;a.ts", None),
            ("a cut-off escape", "1;s;;a%2;a.ts", None),
            ("a signed escape", "1;s;;a%+2;a.ts", None),
            ("too few fields", "1;s;1;a.ts::function::f", None),
            ("unknown version", "2;s;1;a.ts::function::f;a.ts", None),
        ];
        for (name, payload, expected) in scenarios {
            assert_eq!(parse(payload), expected, "{name}");
        }
    }

    #[test]
    fn breadcrumbs() {
        let scenarios = [
            (
                "an entity's breadcrumb",
                "1;b;src/cart.ts::class::Cart::addItem;Cart %E2%80%BA addItem;src/cart.ts",
                breadcrumb(
                    "src/cart.ts::class::Cart::addItem",
                    "Cart › addItem",
                    "src/cart.ts",
                ),
            ),
            (
                "a name containing the id's separator",
                "1;b;a.rs::impl::fmt::Display for Cart::fmt;fmt::Display for Cart %E2%80%BA fmt;a.rs",
                breadcrumb(
                    "a.rs::impl::fmt::Display for Cart::fmt",
                    "fmt::Display for Cart › fmt",
                    "a.rs",
                ),
            ),
            (
                "a path containing a semicolon",
                "1;b;a.ts::function::f;f;dir;a.ts",
                breadcrumb("a.ts::function::f", "f", "dir;a.ts"),
            ),
            ("no breadcrumb", "1;b;a.ts::function::f;;a.ts", None),
            ("no entity", "1;b;;f;a.ts", None),
            (
                "a malformed escape",
                "1;b;a.ts::function::f;f%zz;a.ts",
                None,
            ),
            ("too few fields", "1;b;a.ts::function::f;f", None),
            ("unknown version", "2;b;a.ts::function::f;f;a.ts", None),
        ];
        for (name, payload, expected) in scenarios {
            assert_eq!(parse(payload), expected, "{name}");
        }
    }

    #[test]
    fn writes_what_it_parses() {
        let payloads = [
            "1;c;1;;foo.txt",
            "1;c;1;2;foo.txt",
            "1;a;3;;weird;name.txt",
            "1;d;0;1;gone.txt",
            "1;f;;;foo.txt",
            "1;h;10;;foo.txt",
            "1;e;4-8;3-6;foo.txt",
            "1;e;4-8;;foo.txt",
            "1;e;;3-6;foo.txt",
            "1;s;2;a.ts::function::f%3Bx%25%C3%A9;a.ts",
            "1;s;;a.ts::function::f;a.ts",
            "1;b;a.ts::class::Cart::add;Cart %E2%80%BA add;a.ts",
        ];
        for payload in payloads {
            let record = parse(payload).expect(payload);
            assert_eq!(record.to_string(), payload);
            assert_eq!(record.escape_sequence(), format!("\x1b]1717;{payload}\x07"));
        }
    }

    #[test]
    fn a_path_that_could_end_the_sequence_is_not_written() {
        let record = parse("1;a;1;;a\x07b.txt").expect("a valid record");
        assert_eq!(record.escape_sequence(), "");
    }

    #[test]
    fn finds_records_in_output() {
        let output = format!(
            "{HANDSHAKE}\x1b]1717;1;f;;;a.txt\x07a.txt\n\
             \x1b]1717;2;c;1;;a.txt\x07\x1b]1717;1;c;1;;a.txt\x1b\\ one\n\
             \x1b]1717;1;c;2;;cut-off"
        );
        assert_eq!(
            records(&output).collect::<Vec<_>>(),
            [
                line(LineKind::FileHeader, None, None, "a.txt"),
                line(LineKind::Context, Some(1), None, "a.txt"),
            ]
            .map(|record| record.expect("a record"))
        );
    }

    #[test]
    fn is_requested_by_a_host_that_lists_the_version() {
        assert!(is_requested_by(ENV_VALUE));
        assert!(is_requested_by("V1,V2"));
        assert!(is_requested_by("V2,V1"));
        assert!(!is_requested_by("V2"));
        assert!(!is_requested_by("V10"));
        assert!(!is_requested_by(""));
    }

    #[test]
    fn is_spoken_by_a_renderer_that_says_so() {
        assert!(is_spoken_in(HANDSHAKE.as_bytes()));
        assert!(is_spoken_in(b"\x1b[1mwarning\x1b[0m\n\x1b]1717;V1\x07"));
        assert!(!is_spoken_in(b"\x1b]8;;https://example.com\x07 1717;1"));
    }
}
