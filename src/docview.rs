//! Mochi: the text of Word, Excel, PowerPoint and OpenDocument files as Markdown, for the
//! preview on a computer without LibreOffice (with it, office.rs shows the real pages).
//! Headings, paragraphs, lists and tables; no pictures, no layout. Read in a run of this
//! program of its own, as doctext.rs does, and only so much as a preview shows.

use std::collections::HashMap;
use std::io::Read;
use std::path::Path;

use crate::books::md_escape;

pub const KINDS: &[&str] = &["docx", "docm", "xlsx", "pptx", "odt", "ods", "odp"];

/// What is shown: the start of a long document.
const MAX: usize = 400 << 10;
/// Rows and columns shown of a table or sheet.
const ROWS: usize = 200;
const COLS: usize = 26;
/// Read of one part of the file: a small zip can hold a huge one.
const PART: u64 = 32 << 20;

const CUT: &str = "*Only the beginning is shown.*";

pub fn can(ext: &str) -> bool {
    KINDS.contains(&ext)
}

type Zip = zip::ZipArchive<std::fs::File>;

fn part(z: &mut Zip, name: &str) -> Option<String> {
    let mut b = vec![];
    z.by_name(name).ok()?.take(PART).read_to_end(&mut b).ok()?;
    Some(String::from_utf8_lossy(&b).into_owned())
}

/// The document as Markdown; an error when it can't be read. Empty: it has no text.
pub fn markdown(p: &Path) -> Result<String, String> {
    let ext = p.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
    let f = std::fs::File::open(p).map_err(|e| e.to_string())?;
    let mut z = zip::ZipArchive::new(f).map_err(|e| e.to_string())?;
    let gone = || "Not a document of this kind".to_string();
    let mut out = Out::default();
    match ext.as_str() {
        "docx" | "docm" => flow(&part(&mut z, "word/document.xml").ok_or_else(gone)?, &mut out),
        "pptx" => {
            let mut slides: Vec<(u32, String)> = z.file_names().filter_map(|n| n.ok()).filter_map(|n| Some((n.strip_prefix("ppt/slides/slide")?.strip_suffix(".xml")?.parse().ok()?, n.to_string()))).collect();
            slides.sort();
            if slides.is_empty() {
                return Err(gone());
            }
            for (i, (_, name)) in slides.iter().enumerate() {
                if out.full {
                    break;
                }
                out.block(&format!("### Slide {}", i + 1));
                flow(&part(&mut z, name).unwrap_or_default(), &mut out);
            }
        }
        "xlsx" => workbook(&mut z, &mut out).ok_or_else(gone)?,
        _ => flow(&part(&mut z, "content.xml").ok_or_else(gone)?, &mut out),
    }
    if out.full {
        out.md.push_str(CUT);
    }
    Ok(out.md)
}

#[derive(Default)]
struct Out {
    md: String,
    full: bool,
}

impl Out {
    fn block(&mut self, s: &str) {
        if self.md.len() + s.len() > MAX {
            self.full = true;
        }
        if !self.full {
            self.md.push_str(s);
            self.md.push_str("\n\n");
        }
    }

    /// Rows as a table, its first row the head.
    fn table(&mut self, rows: &[Vec<String>], cut: bool) {
        let used = |r: &Vec<String>| r.iter().rposition(|c| !c.trim().is_empty()).map_or(0, |i| i + 1);
        let cols = rows.iter().map(used).max().unwrap_or(0).min(COLS);
        // Empty rows at the end are nothing left out.
        let end = rows.iter().rposition(|r| used(r) > 0).map_or(0, |i| i + 1);
        let last = end.min(ROWS);
        if cols == 0 {
            return;
        }
        let mut s = String::new();
        for (i, r) in rows[..last].iter().enumerate() {
            s.push('|');
            for c in 0..cols {
                s.push(' ');
                s.push_str(&md_escape(r.get(c).map_or("", |c| c.trim())));
                s.push_str(" |");
            }
            s.push('\n');
            if i == 0 {
                s.push_str(&format!("|{}\n", " --- |".repeat(cols)));
            }
            if s.len() + self.md.len() > MAX {
                self.full = true;
                break;
            }
        }
        self.md.push_str(&s);
        self.md.push('\n');
        if end > ROWS || (cut && end == ROWS) || rows.iter().any(|r| used(r) > COLS) {
            self.md.push_str(&format!("{CUT}\n\n"));
        }
    }
}

enum Ev<'a> {
    /// A tag's name without its namespace, its attributes, and whether it closes itself.
    Open(&'a str, &'a str, bool),
    Close(&'a str),
    Text(&'a str),
}

/// The tags and texts of `x` in order, until `f` says stop.
fn events<'a>(x: &'a str, f: &mut dyn FnMut(Ev<'a>) -> bool) {
    let local = |t: &'a str| {
        let n = t.split(|c: char| c.is_whitespace() || c == '/').next().unwrap_or("");
        n.rsplit(':').next().unwrap_or(n)
    };
    let mut rest = x;
    while let Some(lt) = rest.find('<') {
        if lt > 0 && !f(Ev::Text(&rest[..lt])) {
            return;
        }
        let Some(gt) = rest[lt..].find('>') else { return };
        let tag = &rest[lt + 1..lt + gt];
        rest = &rest[lt + gt + 1..];
        let go = match tag.strip_prefix('/') {
            Some(n) => f(Ev::Close(local(n))),
            None if tag.starts_with(['?', '!']) => true,
            None => f(Ev::Open(local(tag), tag, tag.ends_with('/'))),
        };
        if !go {
            return;
        }
    }
}

/// The value of the attribute called `name`, its namespace left out of account.
fn attr<'a>(tag: &'a str, name: &str) -> Option<&'a str> {
    let mut rest = tag;
    while let Some(eq) = rest.find('=') {
        let key = rest[..eq].trim_end().rsplit(|c: char| c.is_whitespace()).next().unwrap_or("");
        let after = rest[eq + 1..].trim_start();
        let q = after.chars().next().filter(|c| matches!(c, '"' | '\''))?;
        let end = after[1..].find(q)?;
        if key.rsplit(':').next() == Some(name) {
            return Some(&after[1..1 + end]);
        }
        rest = &after[end + 2..];
    }
    None
}

/// Text with paragraphs and tables: Word's, a slide's, or OpenDocument's content. Their
/// tags have the same names once the namespace is off, but for where text stands: in `t`
/// for the first two, right in the paragraph for the last.
fn flow(x: &str, out: &mut Out) {
    let odf = x.contains("office:document-content");
    // Not shown in the document either: notes in the margin, deletions, the plain twin of
    // a drawing.
    const HIDDEN: &[&str] = &["annotation", "tracked-changes", "Fallback", "del", "instrText", "notes"];
    let mut hidden = 0usize;
    let (mut para, mut in_text, mut paras) = (String::new(), 0usize, 0usize);
    let (mut heading, mut item, mut title) = (0usize, false, false);
    let mut lists = 0usize;
    let mut tables = 0usize;
    let mut rows: Vec<Vec<String>> = vec![];
    let mut cell = String::new();
    let (mut again, mut row_again) = (1usize, 1usize);
    let mut cut = false;
    events(x, &mut |e| {
        match e {
            Ev::Open(n, _, closed) if HIDDEN.contains(&n) => hidden += !closed as usize,
            Ev::Close(n) if HIDDEN.contains(&n) => hidden = hidden.saturating_sub(1),
            _ if hidden > 0 => {}
            Ev::Text(t) => {
                if if odf { paras > 0 } else { in_text > 0 } {
                    crate::doctext::decode_into(t, &mut para);
                }
            }
            Ev::Open("t", _, false) => in_text += 1,
            Ev::Close("t") => in_text = in_text.saturating_sub(1),
            Ev::Open(n @ ("p" | "h"), tag, closed) if odf || n == "p" => {
                if !closed {
                    paras += 1;
                    if paras == 1 {
                        para.clear();
                        item = odf && lists > 0;
                        heading = if odf && n == "h" { attr(tag, "outline-level").and_then(|l| l.parse().ok()).unwrap_or(1) } else { 0 };
                    }
                }
            }
            Ev::Close(n @ ("p" | "h")) if odf || n == "p" => {
                paras = paras.saturating_sub(1);
                if paras > 0 {
                    para.push(' ');
                    return true;
                }
                let words = para.split_whitespace().collect::<Vec<_>>().join(" ");
                para.clear();
                if words.is_empty() {
                    return true;
                }
                if tables > 0 {
                    if !cell.is_empty() {
                        cell.push(' ');
                    }
                    cell.push_str(&words);
                    return true;
                }
                let text = md_escape(&words);
                let level = if title { 2 } else { heading.min(6) };
                out.block(&match level {
                    0 if item => format!("- {text}"),
                    0 => text,
                    n => format!("{} {text}", "#".repeat(n)),
                });
            }
            Ev::Open("pStyle", tag, _) => {
                let s = attr(tag, "val").unwrap_or("").to_ascii_lowercase();
                if s == "title" {
                    heading = 1;
                } else if let Some(n) = s.strip_prefix("heading").and_then(|n| n.trim().parse().ok()) {
                    heading = n;
                }
            }
            Ev::Open("numPr", ..) => item = true,
            Ev::Open("list", _, false) => lists += 1,
            Ev::Close("list") => lists = lists.saturating_sub(1),
            // A slide's title.
            Ev::Open("ph", tag, _) => title = matches!(attr(tag, "type"), Some("title" | "ctrTitle")),
            Ev::Close("sp") => title = false,
            Ev::Open("tab" | "br" | "cr" | "s" | "line-break", ..) if paras > 0 => para.push(' '),
            Ev::Open("page", tag, false) if odf => {
                if let Some(n) = attr(tag, "name") {
                    out.block(&format!("### {}", md_escape(&plain(n))));
                }
            }
            Ev::Open("tbl" | "table", tag, false) => {
                tables += 1;
                if tables == 1 {
                    rows.clear();
                    cut = false;
                    // A sheet has a name worth saying; a text's tables are "Table1".
                    if let Some(n) = attr(tag, "name").filter(|_| x.contains("<office:spreadsheet")) {
                        out.block(&format!("### {}", md_escape(&plain(n))));
                    }
                }
            }
            Ev::Close("tbl" | "table") => {
                tables = tables.saturating_sub(1);
                if tables == 0 {
                    out.table(&rows, cut);
                    rows.clear();
                }
            }
            Ev::Open("tr" | "table-row", tag, _) if tables == 1 => {
                row_again = attr(tag, "number-rows-repeated").and_then(|n| n.parse().ok()).unwrap_or(1);
                if rows.len() > ROWS { cut = true } else { rows.push(vec![]) }
            }
            Ev::Close("tr" | "table-row") if tables == 1 && row_again > 1 => {
                // The empty rows to a sheet's end are one row, a million times.
                if let Some(r) = rows.last().filter(|r| r.iter().any(|c| !c.is_empty())).cloned() {
                    rows.extend(std::iter::repeat_n(r, (row_again - 1).min(ROWS)));
                } else {
                    rows.extend(std::iter::repeat_n(vec![], (row_again - 1).min(ROWS)));
                }
                rows.truncate(ROWS + 1);
            }
            Ev::Open("tc" | "table-cell" | "covered-table-cell", tag, closed) if tables == 1 => {
                cell.clear();
                again = attr(tag, "number-columns-repeated").and_then(|n| n.parse().ok()).unwrap_or(1);
                if closed && !cut && let Some(r) = rows.last_mut() {
                    r.extend(std::iter::repeat_n(String::new(), again.min(COLS + 1)));
                    r.truncate(COLS + 1);
                }
            }
            Ev::Close("tc" | "table-cell" | "covered-table-cell") if tables == 1 => {
                let c = std::mem::take(&mut cell);
                if !cut && let Some(r) = rows.last_mut() {
                    r.extend(std::iter::repeat_n(c, again.min(COLS + 1)));
                    r.truncate(COLS + 1);
                }
            }
            _ => {}
        }
        !out.full
    });
}

fn plain(s: &str) -> String {
    let mut o = String::new();
    crate::doctext::decode_into(s, &mut o);
    o
}

/// How a cell's number is meant.
#[derive(Clone, Copy, PartialEq)]
enum As {
    Number,
    Percent,
    Date,
    Time,
    DateTime,
}

fn meant(id: u32, code: Option<&str>) -> As {
    match (id, code) {
        (14..=17, None) => As::Date,
        (18..=21 | 45..=47, None) => As::Time,
        (22, None) => As::DateTime,
        (9 | 10, None) => As::Percent,
        (_, Some(c)) => {
            // Words in quotes, colours in brackets and escaped signs are no part of it.
            let (mut bare, mut quoted, mut bracket, mut skip) = (String::new(), false, false, false);
            for ch in c.split(';').next().unwrap_or("").chars() {
                match ch {
                    _ if skip => skip = false,
                    '"' => quoted = !quoted,
                    _ if quoted => {}
                    '\\' | '_' | '*' => skip = true,
                    '[' => bracket = true,
                    ']' => bracket = false,
                    _ if bracket => {}
                    _ => bare.push(ch.to_ascii_lowercase()),
                }
            }
            let (day, hour) = (bare.contains(['d', 'y']), bare.contains(['h', 's']) && !bare.contains("general"));
            match (day, hour) {
                (true, true) => As::DateTime,
                (true, false) => As::Date,
                (false, true) => As::Time,
                _ if bare.contains('%') => As::Percent,
                _ => As::Number,
            }
        }
        _ => As::Number,
    }
}

/// A number as a person reads it: no `0.30000000000000004`.
fn number(v: f64) -> String {
    if v.abs() >= 1e15 || (v != 0.0 && v.abs() < 1e-9) {
        return format!("{v:e}");
    }
    let s = format!("{v:.9}");
    let s = s.trim_end_matches('0').trim_end_matches('.');
    if s == "-0" { "0".into() } else { s.into() }
}

/// A sheet's day number as a date: day 1 is 1 January 1900, and 1900 has a 29 February
/// there; files from old Macs count from 1904.
fn dated(v: f64, how: As, from_1904: bool) -> String {
    if !(0.0..2_958_466.0).contains(&v) {
        return number(v);
    }
    let mut secs = ((v.fract() * 86_400.0).round()) as i64;
    let mut day = v.trunc() as i64 + if from_1904 { 1462 } else { 0 };
    if secs == 86_400 {
        (secs, day) = (0, day + 1);
    }
    let time = format!("{:02}:{:02}", secs / 3600, secs % 3600 / 60);
    // Days since 1 March of year 0, by Howard Hinnant's reckoning.
    let z = day - 25_569 + if day < 60 { 1 } else { 0 } + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let (d, m) = (doy - (153 * mp + 2) / 5 + 1, if mp < 10 { mp + 3 } else { mp - 9 });
    let y = yoe + era * 400 + (m <= 2) as i64;
    match how {
        As::Time if day == 0 || day == 1462 => time,
        As::Date => format!("{y}-{m:02}-{d:02}"),
        _ => format!("{y}-{m:02}-{d:02} {time}"),
    }
}

/// `BC12` is column 54, counted from 0.
fn column(at: &str) -> Option<usize> {
    let letters = at.bytes().take_while(u8::is_ascii_alphabetic);
    letters.map(|b| (b.to_ascii_uppercase() - b'A') as usize + 1).try_fold(0usize, |n, d| n.checked_mul(26)?.checked_add(d))?.checked_sub(1)
}

fn workbook(z: &mut Zip, out: &mut Out) -> Option<()> {
    let book = part(z, "xl/workbook.xml")?;
    let mut targets: HashMap<String, String> = HashMap::new();
    let rels = part(z, "xl/_rels/workbook.xml.rels").unwrap_or_default();
    events(&rels, &mut |e| {
        if let Ev::Open("Relationship", t, _) = e && let (Some(id), Some(to)) = (attr(t, "Id"), attr(t, "Target")) {
            targets.insert(id.into(), to.strip_prefix('/').map_or_else(|| format!("xl/{to}"), String::from));
        }
        true
    });
    let (mut sheets, mut from_1904) = (vec![], false);
    events(&book, &mut |e| {
        match e {
            Ev::Open("sheet", t, _) => sheets.push((plain(attr(t, "name").unwrap_or("Sheet")), t.split_whitespace().find_map(|a| a.strip_prefix("r:id=")).map(|v| v.trim_matches(|c| matches!(c, '"' | '\'' | '/')).to_string()).unwrap_or_default())),
            Ev::Open("workbookPr", t, _) => from_1904 = matches!(attr(t, "date1904"), Some("1" | "true")),
            _ => {}
        }
        true
    });
    // The words, which cells name by number; how they sound (rPh) is left out.
    let mut words: Vec<String> = vec![];
    let (mut on, mut sound) = (false, false);
    let shared = part(z, "xl/sharedStrings.xml").unwrap_or_default();
    events(&shared, &mut |e| {
        match e {
            Ev::Open("si", ..) => words.push(String::new()),
            Ev::Open("rPh", _, false) => sound = true,
            Ev::Close("rPh") => sound = false,
            Ev::Open("t", _, false) => on = true,
            Ev::Close("t") => on = false,
            Ev::Text(t) if on && !sound => {
                if let Some(w) = words.last_mut() {
                    crate::doctext::decode_into(t, w);
                }
            }
            _ => {}
        }
        true
    });
    // What each cell style makes of a number.
    let (mut codes, mut styles, mut in_xfs) = (HashMap::<u32, String>::new(), vec![], false);
    let sheet_styles = part(z, "xl/styles.xml").unwrap_or_default();
    events(&sheet_styles, &mut |e| {
        match e {
            Ev::Open("numFmt", t, _) => {
                if let (Some(id), Some(c)) = (attr(t, "numFmtId").and_then(|n| n.parse().ok()), attr(t, "formatCode")) {
                    codes.insert(id, plain(c));
                }
            }
            Ev::Open("cellXfs", _, false) => in_xfs = true,
            Ev::Close("cellXfs") => in_xfs = false,
            Ev::Open("xf", t, _) if in_xfs => {
                let id = attr(t, "numFmtId").and_then(|n| n.parse().ok()).unwrap_or(0);
                styles.push(meant(id, codes.get(&id).map(String::as_str)));
            }
            _ => {}
        }
        true
    });
    let many = sheets.len() > 1;
    for (name, id) in sheets {
        if out.full {
            break;
        }
        let Some(x) = targets.get(&id).and_then(|t| part(z, t)) else { continue };
        if many {
            out.block(&format!("### {}", md_escape(&name)));
        }
        let mut rows: Vec<Vec<String>> = vec![];
        let (mut col, mut kind, mut how) = (0usize, "", As::Number);
        let (mut val, mut reading, mut cut) = (String::new(), false, false);
        events(&x, &mut |e| {
            match e {
                Ev::Open("row", t, _) => {
                    // Rows without a cell are left out of the file; a gap shows as one.
                    let at = attr(t, "r").and_then(|n| n.parse::<usize>().ok()).unwrap_or(rows.len() + 1);
                    if at > rows.len() + 1 && !rows.is_empty() {
                        rows.push(vec![]);
                    }
                    if rows.len() >= ROWS {
                        cut = true;
                        return false;
                    }
                    rows.push(vec![]);
                    col = 0;
                }
                Ev::Open("c", t, closed) => {
                    col = attr(t, "r").and_then(column).unwrap_or(col);
                    kind = attr(t, "t").unwrap_or("n");
                    how = attr(t, "s").and_then(|s| s.parse::<usize>().ok()).and_then(|i| styles.get(i).copied()).unwrap_or(As::Number);
                    val.clear();
                    col += closed as usize;
                }
                Ev::Open("v" | "t", _, false) => reading = true,
                Ev::Close("v" | "t") => reading = false,
                Ev::Text(t) if reading => crate::doctext::decode_into(t, &mut val),
                Ev::Close("c") => {
                    let said = match (kind, val.trim().parse::<f64>()) {
                        ("s", _) => val.trim().parse::<usize>().ok().and_then(|i| words.get(i).cloned()).unwrap_or_default(),
                        ("b", _) => if val.trim() == "1" { "TRUE" } else { "FALSE" }.into(),
                        ("n", Ok(v)) => match how {
                            As::Number => number(v),
                            As::Percent => format!("{}%", number(v * 100.0)),
                            h => dated(v, h, from_1904),
                        },
                        _ => val.clone(),
                    };
                    if let Some(r) = rows.last_mut().filter(|_| col <= COLS) {
                        r.resize(col.max(r.len()), String::new());
                        r.push(said.split_whitespace().collect::<Vec<_>>().join(" "));
                    }
                    col += 1;
                }
                _ => {}
            }
            true
        });
        out.table(&rows, cut);
    }
    Some(())
}

/// The document's Markdown, read in a run of its own; why not, in a person's words.
pub fn read(p: &Path) -> Result<String, String> {
    let bad = || "This document can't be read".to_string();
    let md = if cfg!(test) {
        markdown(p).map_err(|_| bad())?
    } else {
        let exe = std::env::current_exe().map_err(|_| bad())?;
        let mut c = crate::media::tool_cmd(std::process::Command::new(exe));
        c.arg("--doc-preview").arg(p);
        let out = crate::media::output_capped(c, std::time::Duration::from_secs(20), 2 * MAX as u64, &|| false).ok_or_else(bad)?;
        String::from_utf8(out).map_err(|_| bad())?
    };
    if md.trim().is_empty() { Err("There is no text in this document".into()) } else { Ok(md) }
}

/// `mochi --doc-preview FILE`: its Markdown on stdout. Exit 1 when it can't be read.
pub fn main(p: &Path) -> i32 {
    use std::io::Write;
    markdown(p).map_or(1, |t| std::io::stdout().write_all(t.as_bytes()).is_err() as i32)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::doctext::tests::write_zip;

    fn dir(name: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("mochi-docview-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn a_word_file_shows_its_headings_lists_and_tables() {
        let d = dir("docx");
        let f = d.join("a.docx");
        write_zip(&f, &[("word/document.xml", r#"<?xml version="1.0"?><w:document><w:body>
            <w:p><w:pPr><w:pStyle w:val="Heading1"/></w:pPr><w:r><w:t>Plan &amp; cost</w:t></w:r></w:p>
            <w:p><w:r><w:t xml:space="preserve">Two </w:t></w:r><w:del><w:r><w:t>old</w:t></w:r></w:del><w:r><w:t>*stars*</w:t></w:r></w:p>
            <w:p><w:pPr><w:numPr/></w:pPr><w:r><w:t>first</w:t></w:r></w:p>
            <w:tbl><w:tr><w:tc><w:p><w:r><w:t>Item</w:t></w:r></w:p></w:tc><w:tc><w:p><w:r><w:t>Price</w:t></w:r></w:p></w:tc></w:tr>
            <w:tr><w:tc><w:p><w:r><w:t>a|b</w:t></w:r></w:p></w:tc><w:tc><w:p/></w:tc></w:tr></w:tbl></w:body></w:document>"#)]);
        assert_eq!(markdown(&f).unwrap(), "# Plan & cost\n\nTwo \\*stars\\*\n\n- first\n\n| Item | Price |\n| --- | --- |\n| a\\|b |  |\n\n");
        std::fs::write(&f, b"no zip").unwrap();
        assert!(read(&f).is_err());
        write_zip(&f, &[("word/document.xml", "<w:document><w:body/></w:document>")]);
        assert_eq!(read(&f).unwrap_err(), "There is no text in this document");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn a_sheet_shows_words_numbers_and_dates_in_their_cells() {
        let d = dir("xlsx");
        let f = d.join("a.xlsx");
        write_zip(&f, &[
            ("xl/workbook.xml", r#"<workbook><sheets><sheet name="Costs" sheetId="1" r:id="rId7"/><sheet name="Empty" sheetId="2" r:id="rId8"/></sheets></workbook>"#),
            ("xl/_rels/workbook.xml.rels", r#"<Relationships><Relationship Id="rId7" Target="worksheets/sheet1.xml"/><Relationship Id="rId8" Target="/xl/worksheets/sheet2.xml"/></Relationships>"#),
            ("xl/sharedStrings.xml", "<sst><si><t>Rent</t><rPh><t>no</t></rPh></si><si><r><t>Cof</t></r><r><t>fee</t></r></si></sst>"),
            ("xl/styles.xml", r#"<styleSheet><numFmts><numFmt numFmtId="170" formatCode="[Red]d mmm yyyy"/></numFmts><cellStyleXfs><xf numFmtId="9"/></cellStyleXfs><cellXfs><xf numFmtId="0"/><xf numFmtId="14"/><xf numFmtId="170"/><xf numFmtId="9"/><xf numFmtId="22"/></cellXfs></styleSheet>"#),
            ("xl/worksheets/sheet1.xml", r#"<worksheet><sheetData><row r="1"><c r="A1" t="s"><v>0</v></c><c r="C1"><v>0.30000000000000004</v></c></row>
              <row r="2"><c r="A2" t="s"><v>1</v></c><c r="B2" s="1"><v>45292</v></c><c r="C2" s="2"><v>60</v></c></row>
              <row r="3"><c r="A3" t="b"><v>1</v></c><c r="B3" s="3"><v>0.25</v></c><c r="C3" s="4"><v>45292.75</v></c></row></sheetData></worksheet>"#),
            ("xl/worksheets/sheet2.xml", "<worksheet><sheetData/></worksheet>"),
        ]);
        assert_eq!(markdown(&f).unwrap(), "### Costs\n\n| Rent |  | 0.3 |\n| --- | --- | --- |\n| Coffee | 2024-01-01 | 1900-02-28 |\n| TRUE | 25% | 2024-01-01 18:00 |\n\n### Empty\n\n");
        assert_eq!((column("A1"), column("Z9"), column("AA1"), column("BC12"), column("7")), (Some(0), Some(25), Some(26), Some(54), None));
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn slides_and_open_documents_in_order() {
        let d = dir("odf");
        let f = d.join("a.pptx");
        let slide = |t: &str| format!(r#"<p:sld><p:sp><p:nvPr><p:ph type="title"/></p:nvPr><a:p><a:r><a:t>{t}</a:t></a:r></a:p></p:sp><p:sp><a:p><a:r><a:t>body</a:t></a:r></a:p></p:sp></p:sld>"#);
        write_zip(&f, &[("ppt/slides/slide10.xml", &slide("Ten")), ("ppt/slides/slide2.xml", &slide("Two"))]);
        assert_eq!(markdown(&f).unwrap(), "### Slide 1\n\n## Two\n\nbody\n\n### Slide 2\n\n## Ten\n\nbody\n\n");
        let f = d.join("a.odt");
        write_zip(&f, &[("content.xml", r#"<office:document-content><office:text><text:h text:outline-level="2">Head</text:h><text:p>One<text:s text:c="3"/><text:span>two</text:span></text:p><text:list><text:list-item><text:p>point</text:p></text:list-item></text:list></office:text></office:document-content>"#)]);
        assert_eq!(markdown(&f).unwrap(), "## Head\n\nOne two\n\n- point\n\n");
        let f = d.join("a.ods");
        write_zip(&f, &[("content.xml", r#"<office:document-content><office:spreadsheet><table:table table:name="S1"><table:table-row><table:table-cell><text:p>a</text:p></table:table-cell><table:table-cell table:number-columns-repeated="2"/><table:table-cell><text:p>1.5</text:p></table:table-cell><table:table-cell table:number-columns-repeated="16000"/></table:table-row><table:table-row table:number-rows-repeated="1048575"><table:table-cell table:number-columns-repeated="16384"/></table:table-row></table:table></office:spreadsheet></office:document-content>"#)]);
        assert_eq!(markdown(&f).unwrap(), "### S1\n\n| a |  |  | 1.5 |\n| --- | --- | --- | --- |\n\n");
        let _ = std::fs::remove_dir_all(&d);
    }

    /// Cut, flipped and repeated samples end quickly, without a panic.
    #[test]
    fn a_harmed_document_ends() {
        let x = r#"<w:document><w:tbl><w:tr><w:tc><w:p><w:t>é &amp; ü</w:t></w:p></w:tc></w:tr></w:tbl><w:p w:a='1' b="2><w:t>x"#;
        for i in 0..=x.len() {
            if x.is_char_boundary(i) {
                flow(&x[..i], &mut Out::default());
                flow(&x[i..], &mut Out::default());
            }
        }
        let _ = (attr("a=", "a"), attr("a=\"", "a"), attr("=\"x\"", ""), attr("a='1'b", "b"));
        flow(&"<w:tbl><w:tr><w:tc>".repeat(20_000), &mut Out::default());
    }
}
