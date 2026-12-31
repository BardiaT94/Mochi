//! Mochi: the words inside documents, for the contents search on every system, with
//! nothing to install: PDF (pdf-extract), and the zipped XML of Word, PowerPoint, Excel,
//! OpenDocument and EPUB files.
//!
//! A damaged file can make the PDF reader panic, and the release build ends on a panic,
//! so each file is read by a run of this program of its own (`mochi --doc-text FILE`):
//! one that dies costs only that file. What was read is kept in the cache, by path, size
//! and time, so the next search is instant.

use std::io::Read;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// The kinds read for their words.
const KINDS: &[&str] = &["pdf", "docx", "docm", "pptx", "xlsx", "odt", "odp", "ods", "epub"];

/// Text kept per file: more is cut.
const MAX_TEXT: usize = 8 << 20;

/// A file a document reader takes longer than this on is left out.
const TIMEOUT: Duration = Duration::from_secs(20);

/// Cache size kept, oldest files dropped first.
const CACHE_MAX: u64 = 256 << 20;

pub fn is_doc(ext: &str) -> bool {
    KINDS.iter().any(|k| k.eq_ignore_ascii_case(ext))
}

/// The words of `p` (whitespace tidied: one space, a line break between paragraphs), or
/// None when it has none or can't be read.
pub fn text(p: &Path) -> Option<String> {
    let meta = std::fs::metadata(p).ok()?;
    let key = cache_key(p, &meta);
    let cached = key.as_ref().map(|k| cache_dir().join(k));
    if let Some(t) = cached.as_ref().and_then(|c| std::fs::read_to_string(c).ok()) {
        return (!t.is_empty()).then_some(t);
    }
    let t = read_isolated(p).unwrap_or_default();
    if let Some(c) = cached {
        let _ = std::fs::create_dir_all(cache_dir());
        // An empty file says "nothing in it", so a broken one is not read again.
        let _ = std::fs::write(&c, &t);
        trim_cache_once();
    }
    (!t.is_empty()).then_some(t)
}

/// `text`, read in a run of its own (in-process under test, where a panic is caught).
fn read_isolated(p: &Path) -> Option<String> {
    if cfg!(test) {
        let p = p.to_path_buf();
        return std::panic::catch_unwind(move || extract(&p).ok()).ok().flatten();
    }
    let exe = std::env::current_exe().ok()?;
    let mut c = crate::media::tool_cmd(std::process::Command::new(exe));
    c.arg("--doc-text").arg(p);
    let out = crate::media::output_capped(c, TIMEOUT, MAX_TEXT as u64 + 1024, &|| false)?;
    String::from_utf8(out).ok()
}

/// `mochi --doc-text FILE`: the words of FILE on stdout. Exit 1 when it can't be read.
pub fn main(p: &Path) -> i32 {
    use std::io::Write;
    match extract(p) {
        Ok(t) => {
            let _ = std::io::stdout().write_all(t.as_bytes());
            0
        }
        Err(_) => 1,
    }
}

/// The words of `p`, read here.
pub fn extract(p: &Path) -> Result<String, String> {
    let ext = p.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
    let raw = if ext == "pdf" {
        let bytes = std::fs::read(p).map_err(|e| e.to_string())?;
        pdf_extract::extract_text_from_mem(&bytes).map_err(|e| e.to_string())?
    } else {
        zipped_text(p, &ext)?
    };
    let mut t = tidy(&raw);
    if t.len() > MAX_TEXT {
        let mut cut = MAX_TEXT;
        while !t.is_char_boundary(cut) {
            cut -= 1;
        }
        t.truncate(cut);
    }
    Ok(t)
}

/// The XML parts of a zipped document that hold its words, in reading order.
fn zipped_text(p: &Path, ext: &str) -> Result<String, String> {
    let f = std::fs::File::open(p).map_err(|e| e.to_string())?;
    let mut z = zip::ZipArchive::new(f).map_err(|e| e.to_string())?;
    let names: Vec<String> = z.file_names().filter_map(|n| n.ok().map(|n| n.into_owned())).collect();
    let mut parts: Vec<String> = match ext {
        "docx" | "docm" => ["word/document.xml", "word/footnotes.xml", "word/endnotes.xml"].iter().map(|s| s.to_string()).filter(|n| names.contains(n)).collect(),
        "pptx" => {
            let mut v: Vec<(u32, String)> = names.iter().filter_map(|n| Some((n.strip_prefix("ppt/slides/slide")?.strip_suffix(".xml")?.parse().ok()?, n.clone()))).collect();
            v.sort();
            v.into_iter().map(|x| x.1).collect()
        }
        "xlsx" => names.iter().filter(|n| *n == "xl/sharedStrings.xml").cloned().collect(),
        "epub" => names.iter().filter(|n| [".xhtml", ".html", ".htm"].iter().any(|e| n.to_lowercase().ends_with(e))).cloned().collect(),
        _ => names.iter().filter(|n| *n == "content.xml").cloned().collect(),
    };
    parts.dedup();
    let mut out = String::new();
    for n in parts {
        let mut s = String::new();
        if let Ok(mut e) = z.by_name(&n) {
            let _ = e.by_ref().take(64 << 20).read_to_string(&mut s);
        }
        out.push_str(&xml_text(&s));
        out.push('\n');
        if out.len() > MAX_TEXT {
            break;
        }
    }
    Ok(out)
}

/// The text of XML or XHTML: tags dropped, a line break where a paragraph, row or line
/// ends, a space for a tab, entities decoded.
fn xml_text(x: &str) -> String {
    let mut out = String::with_capacity(x.len() / 3);
    let mut rest = x;
    while let Some(lt) = rest.find('<') {
        decode_into(&rest[..lt], &mut out);
        let Some(gt) = rest[lt..].find('>') else { break };
        let tag = &rest[lt + 1..lt + gt];
        rest = &rest[lt + gt + 1..];
        let closing = tag.starts_with('/');
        let name = tag.trim_start_matches('/').split(|c: char| c.is_whitespace() || c == '/').next().unwrap_or("");
        let local = name.rsplit(':').next().unwrap_or(name).to_ascii_lowercase();
        // Skipped whole: what a browser never shows.
        if !closing && (local == "script" || local == "style") {
            let end = format!("</{name}");
            rest = rest.find(&end).map_or("", |i| &rest[i..]);
            continue;
        }
        match local.as_str() {
            "p" | "h" | "h1" | "h2" | "h3" | "h4" | "h5" | "h6" | "li" | "tr" | "div" | "si" | "row" | "title" if closing => out.push('\n'),
            "br" | "line-break" | "cr" => out.push('\n'),
            "tab" | "s" | "td" | "tc" => out.push(' '),
            _ => {}
        }
    }
    decode_into(rest, &mut out);
    out
}

pub(crate) fn decode_into(s: &str, out: &mut String) {
    let mut rest = s;
    while let Some(i) = rest.find('&') {
        out.push_str(&rest[..i]);
        rest = &rest[i..];
        let Some(semi) = rest[..rest.len().min(12)].find(';') else {
            out.push('&');
            rest = &rest[1..];
            continue;
        };
        let ent = &rest[1..semi];
        let c = match ent {
            "amp" => Some('&'),
            "lt" => Some('<'),
            "gt" => Some('>'),
            "quot" => Some('"'),
            "apos" => Some('\''),
            "nbsp" => Some(' '),
            _ => ent.strip_prefix("#x").or_else(|| ent.strip_prefix("#X")).and_then(|h| u32::from_str_radix(h, 16).ok()).or_else(|| ent.strip_prefix('#').and_then(|d| d.parse().ok())).and_then(char::from_u32),
        };
        match c {
            Some(c) => {
                out.push(c);
                rest = &rest[semi + 1..];
            }
            None => {
                out.push('&');
                rest = &rest[1..];
            }
        }
    }
    out.push_str(rest);
}

/// Whitespace as the search wants it: a word broken over a line by a hyphen joined
/// again, a run with one line break a space (so a phrase across a line is found), a
/// run with more a single line break (a paragraph's end).
pub fn tidy(t: &str) -> String {
    let mut out = String::with_capacity(t.len());
    let mut it = t.chars().peekable();
    while let Some(c) = it.next() {
        if c.is_whitespace() {
            let mut lines = (c == '\n') as u32;
            while let Some(&n) = it.peek().filter(|n| n.is_whitespace()) {
                lines += (n == '\n') as u32;
                it.next();
            }
            if out.is_empty() || it.peek().is_none() {
                continue;
            }
            // "reduc-\ntion" was one word.
            if lines == 1 && out.ends_with('-') && out[..out.len() - 1].chars().last().is_some_and(char::is_alphabetic) && it.peek().is_some_and(|n| n.is_lowercase()) {
                out.pop();
                continue;
            }
            out.push(if lines >= 2 { '\n' } else { ' ' });
        } else if c != '\0' {
            out.push(c);
        }
    }
    out
}

fn cache_dir() -> PathBuf {
    let base = if cfg!(test) { None } else { dirs::cache_dir() };
    base.unwrap_or_else(|| std::env::temp_dir()).join("maia/doc-text")
}

/// Path, size and time: a changed file is read again.
fn cache_key(p: &Path, m: &std::fs::Metadata) -> Option<String> {
    use std::hash::{Hash, Hasher};
    let t = m.modified().ok()?.duration_since(std::time::UNIX_EPOCH).ok()?;
    let mut h = std::collections::hash_map::DefaultHasher::new();
    (p, m.len(), t.as_nanos()).hash(&mut h);
    Some(format!("{:016x}.txt", h.finish()))
}

/// Once a run: past CACHE_MAX, the files used longest ago go.
fn trim_cache_once() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        std::thread::spawn(|| {
            let Ok(rd) = std::fs::read_dir(cache_dir()) else { return };
            let mut v: Vec<(std::time::SystemTime, u64, PathBuf)> = rd.flatten().filter_map(|e| {
                let m = e.metadata().ok()?;
                Some((m.modified().ok()?, m.len(), e.path()))
            }).collect();
            let mut total: u64 = v.iter().map(|x| x.1).sum();
            v.sort();
            for (_, len, p) in v {
                if total <= CACHE_MAX {
                    break;
                }
                if std::fs::remove_file(&p).is_ok() {
                    total -= len;
                }
            }
        });
    });
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use std::io::Write;

    /// A one-page PDF saying `words` in Helvetica, its cross-reference table exact.
    pub(crate) fn write_pdf(p: &Path, words: &str) {
        let stream = format!("BT /F1 12 Tf 72 712 Td ({words}) Tj ET");
        let objs = [
            "<< /Type /Catalog /Pages 2 0 R >>".to_string(),
            "<< /Type /Pages /Kids [3 0 R] /Count 1 >>".to_string(),
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Contents 4 0 R /Resources << /Font << /F1 5 0 R >> >> >>".to_string(),
            format!("<< /Length {} >>\nstream\n{stream}\nendstream", stream.len()),
            "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>".to_string(),
        ];
        let mut out = b"%PDF-1.4\n".to_vec();
        let mut at = vec![];
        for (i, o) in objs.iter().enumerate() {
            at.push(out.len());
            out.extend(format!("{} 0 obj\n{o}\nendobj\n", i + 1).bytes());
        }
        let xref = out.len();
        out.extend(format!("xref\n0 {}\n0000000000 65535 f \n", objs.len() + 1).bytes());
        for a in at {
            out.extend(format!("{a:010} 00000 n \n").bytes());
        }
        out.extend(format!("trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n", objs.len() + 1).bytes());
        std::fs::write(p, out).unwrap();
    }

    /// A zipped document with these parts.
    pub(crate) fn write_zip(p: &Path, parts: &[(&str, &str)]) {
        let mut w = zip::ZipWriter::new(std::fs::File::create(p).unwrap());
        for (n, body) in parts {
            w.start_file(*n, zip::write::SimpleFileOptions::default()).unwrap();
            w.write_all(body.as_bytes()).unwrap();
        }
        w.finish().unwrap();
    }

    #[test]
    fn words_of_pdf_word_slides_sheets_and_epub() {
        let d = std::env::temp_dir().join(format!("mochi-doctext-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let pdf = d.join("paper.pdf");
        write_pdf(&pdf, "Lattice reduction for NTT");
        assert!(extract(&pdf).unwrap().contains("Lattice reduction for NTT"));
        let docx = d.join("notes.docx");
        write_zip(&docx, &[("word/document.xml", "<w:document><w:body><w:p><w:r><w:t>Lattice reduc-</w:t></w:r></w:p><w:p><w:t>tion &amp; more</w:t><w:tab/><w:t>&#1587;&#1604;&#1575;&#1605;</w:t></w:p><w:p></w:p><w:p><w:t>Next part</w:t></w:p></w:body></w:document>")]);
        assert_eq!(extract(&docx).unwrap(), "Lattice reduction & more سلام\nNext part", "a hyphen joined, a paragraph a line");
        let pptx = d.join("talk.pptx");
        write_zip(&pptx, &[("ppt/slides/slide10.xml", "<a:p><a:t>ten</a:t></a:p>"), ("ppt/slides/slide2.xml", "<a:p><a:t>two</a:t></a:p>"), ("ppt/slides/slide1.xml", "<a:p><a:t>one</a:t></a:p>")]);
        assert_eq!(extract(&pptx).unwrap(), "one\ntwo\nten", "slides in order");
        let xlsx = d.join("budget.xlsx");
        write_zip(&xlsx, &[("xl/sharedStrings.xml", "<sst><si><t>Rent</t></si><si><t>Coffee</t></si></sst>")]);
        assert_eq!(extract(&xlsx).unwrap(), "Rent Coffee");
        let epub = d.join("book.epub");
        write_zip(&epub, &[("OEBPS/ch1.xhtml", "<html><head><style>p{}</style><title>T</title></head><body><p>Once upon</p><p>a time</p></body></html>")]);
        assert_eq!(extract(&epub).unwrap(), "T Once upon a time", "no style text");
        // Not a document: nothing, and no panic.
        let bad = d.join("broken.pdf");
        std::fs::write(&bad, b"%PDF-1.4 nothing else").unwrap();
        assert_eq!(text(&bad), None);
        assert!(text(&pdf).is_some_and(|t| t.contains("reduction")), "read through the cache");
        let _ = std::fs::remove_dir_all(&d);
    }
}
