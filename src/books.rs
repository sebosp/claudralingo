//! The books: the `.epub` and `.txt` files of a folder chosen in the settings (Standard Ebooks,
//! Project Gutenberg...), typed from their first chapter on, the place kept per book. The front
//! and back matter of the epubs and the license of Gutenberg are left out, the text is cleaned
//! as a pasted one, see [`crate::pasted`]. The code of the books (`<pre>`) keeps its lines and
//! their indentation: a paragraph with line breaks is code.
// The browser has no folder of books: the reading of the files is only for the computers.
#![cfg_attr(target_arch = "wasm32", allow(dead_code, unused_imports))]
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use serde::{Deserialize, Serialize};

use crate::klavaro::draw_paragraph;

/// The platforms with a folder of books: not the browser nor the phones.
pub const AVAILABLE: bool = cfg!(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")));

/// About the characters of an exercise: whole paragraphs up to it.
const EXERCISE_CHARS: usize = 450;
/// A longer paragraph is cut after a sentence, in pieces of about this many characters.
const PIECE_CHARS: usize = 320;

/// Where one is in a book.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct BookPlace {
    pub chapter: usize,
    /// The piece of the chapter, see [`pieces`].
    pub piece: usize,
}

/// The books of the folder and where one is in them.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct BooksProgress {
    pub folder: Option<String>,
    /// The file name of the book being read.
    pub current: Option<String>,
    pub places: BTreeMap<String, BookPlace>,
    /// The share of each book typed or skipped, in percent, as the lessons list it.
    pub percents: BTreeMap<String, u8>,
}

impl BooksProgress {
    pub fn place(&self) -> BookPlace {
        self.current.as_ref().and_then(|f| self.places.get(f)).copied().unwrap_or_default()
    }

    pub fn set_place(&mut self, place: BookPlace) {
        if let Some(file) = self.current.clone() {
            self.places.insert(file, place);
        }
    }

    /// The share of the book being read before its place, kept for the lessons.
    pub fn remember_percent(&mut self, typeable: &impl Fn(char) -> bool) {
        let (Some(folder), Some(file)) = (self.folder.clone(), self.current.clone()) else {
            return;
        };
        if let Ok(book) = open(&folder, &file) {
            self.percents.insert(file, percent(&book, self.place(), typeable));
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Chapter {
    pub title: String,
    pub paragraphs: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Book {
    pub title: String,
    pub author: String,
    /// The `dc:language` of an epub, "nl", "en-GB"...
    pub language: Option<String>,
    pub chapters: Vec<Chapter>,
}

impl Book {
    /// The language of the text, "nl" or "en", from its most common short words; `None` when
    /// they do not say. The `dc:language` is often wrong: Calibre writes "en" in the Dutch books
    /// it converts (Clavell's Tai-Pan in Dutch, 2026-11-22).
    pub fn text_language(&self) -> Option<&'static str> {
        text_language(self.chapters.iter().flat_map(|c| c.paragraphs.iter()).map(String::as_str))
    }
}

/// See [`Book::text_language`]: the first words of the paragraphs, about 5000.
pub fn text_language<'a>(paragraphs: impl Iterator<Item = &'a str>) -> Option<&'static str> {
    // Frequent words of one language that are rare in the other.
    const DUTCH: [&str; 20] =
        ["de", "het", "een", "van", "niet", "ik", "zijn", "met", "maar", "ook", "naar", "wat", "hij", "zij", "je", "er", "op", "dat", "voor", "werd"];
    const ENGLISH: [&str; 20] =
        ["the", "and", "of", "to", "that", "it", "was", "he", "with", "his", "you", "not", "but", "for", "had", "her", "they", "this", "on", "at"];
    let (mut dutch, mut english) = (0usize, 0usize);
    let words = paragraphs.flat_map(|p| p.split(|c: char| !c.is_alphabetic())).filter(|w| !w.is_empty()).take(5000);
    for word in words {
        let word = word.to_lowercase();
        dutch += usize::from(DUTCH.contains(&word.as_str()));
        english += usize::from(ENGLISH.contains(&word.as_str()));
    }
    const ENOUGH: usize = 30;
    if dutch >= ENOUGH && dutch > 2 * english {
        Some("nl")
    } else if english >= ENOUGH && english > 2 * dutch {
        Some("en")
    } else {
        None
    }
}

/// A book of the folder, as the lessons list it.
#[derive(Debug, Clone, PartialEq)]
pub struct BookFile {
    pub file: String,
    pub title: String,
    pub author: String,
}

/// The exercise of a place of a book: its text and the place after it.
#[derive(Debug, Clone, PartialEq)]
pub struct Part {
    pub text: String,
    pub next: Option<BookPlace>,
    /// The chapter, 0 based, its title, the number of chapters and the share of the chapter
    /// typed before the part.
    pub chapter: usize,
    pub chapter_title: String,
    pub chapters: usize,
    pub percent: usize,
}

/// The pieces of a chapter to type, cleaned for the keyboard: its title, then its paragraphs,
/// the long ones cut after a sentence.
pub fn pieces(chapter: &Chapter, typeable: &impl Fn(char) -> bool) -> Vec<String> {
    let mut pieces = Vec::new();
    let title = crate::pasted::clean(&chapter.title, typeable);
    if !title.is_empty() && chapter.paragraphs.first().is_none_or(|p| crate::pasted::clean(p, typeable) != title) {
        pieces.push(title);
    }
    for paragraph in &chapter.paragraphs {
        if paragraph.contains('\n') {
            pieces.extend(code_pieces(paragraph, typeable));
            continue;
        }
        let clean = crate::pasted::clean(paragraph, typeable);
        if clean.is_empty() {
            continue;
        }
        pieces.extend(cut(&clean, PIECE_CHARS));
    }
    pieces
}

/// A line of code for the keyboard: its spaces kept, a tab four of them.
fn clean_code_line(line: &str, typeable: &impl Fn(char) -> bool) -> String {
    let mut clean = String::new();
    for c in line.chars() {
        match c {
            '\t' => clean.push_str("    "),
            ' ' | '\u{a0}' => clean.push(' '),
            c => clean.push_str(&crate::pasted::clean(&c.to_string(), typeable)),
        }
    }
    clean.trim_end().to_string()
}

/// A block of code in pieces of whole lines of about [`PIECE_CHARS`], the lines of a piece ended
/// by the paragraph symbol as the paragraphs, the empty lines left out.
fn code_pieces(code: &str, typeable: &impl Fn(char) -> bool) -> Vec<String> {
    let mut pieces: Vec<String> = Vec::new();
    let mut piece = String::new();
    for line in code.lines().map(|l| clean_code_line(l, typeable)).filter(|l| !l.trim().is_empty()) {
        if !piece.is_empty() && piece.chars().count() + line.chars().count() > PIECE_CHARS {
            pieces.push(std::mem::take(&mut piece));
        }
        if !piece.is_empty() {
            piece.push(crate::klavaro::UPSYM);
            piece.push('\n');
        }
        piece.push_str(&line);
    }
    if !piece.is_empty() {
        pieces.push(piece);
    }
    pieces
}

/// The share of the book before `place`, in percent of its characters.
pub fn percent(book: &Book, place: BookPlace, typeable: &impl Fn(char) -> bool) -> u8 {
    let (mut before, mut all) = (0, 0);
    for (i, chapter) in book.chapters.iter().enumerate() {
        for (j, piece) in pieces(chapter, typeable).iter().enumerate() {
            let n = piece.chars().count();
            all += n;
            if i < place.chapter || (i == place.chapter && j < place.piece) {
                before += n;
            }
        }
    }
    (100 * before / all.max(1)).min(100) as u8
}

/// A paragraph in pieces of about `max` characters, cut after the sentences, or the words of a
/// sentence too long.
fn cut(paragraph: &str, max: usize) -> Vec<String> {
    if paragraph.chars().count() <= max {
        return vec![paragraph.to_string()];
    }
    let mut sentences: Vec<String> = Vec::new();
    let mut sentence = String::new();
    let chars: Vec<char> = paragraph.chars().collect();
    for (i, c) in chars.iter().enumerate() {
        sentence.push(*c);
        let ends = matches!(c, '.' | '!' | '?' | ';') || (matches!(c, '"' | '\'' | ')') && i > 0 && matches!(chars[i - 1], '.' | '!' | '?'));
        if ends && chars.get(i + 1) == Some(&' ') {
            sentences.push(std::mem::take(&mut sentence).trim().to_string());
        }
    }
    if !sentence.trim().is_empty() {
        sentences.push(sentence.trim().to_string());
    }
    let mut pieces: Vec<String> = Vec::new();
    let mut piece = String::new();
    for sentence in sentences {
        for word in split_long(&sentence, max) {
            if !piece.is_empty() && piece.chars().count() + 1 + word.chars().count() > max {
                pieces.push(std::mem::take(&mut piece));
            }
            if !piece.is_empty() {
                piece.push(' ');
            }
            piece.push_str(&word);
        }
    }
    if !piece.is_empty() {
        pieces.push(piece);
    }
    pieces
}

/// A sentence longer than `max` in runs of words.
fn split_long(sentence: &str, max: usize) -> Vec<String> {
    if sentence.chars().count() <= max {
        return vec![sentence.to_string()];
    }
    let mut runs = Vec::new();
    let mut run = String::new();
    for word in sentence.split(' ') {
        if !run.is_empty() && run.chars().count() + 1 + word.chars().count() > max {
            runs.push(std::mem::take(&mut run));
        }
        if !run.is_empty() {
            run.push(' ');
        }
        run.push_str(word);
    }
    if !run.is_empty() {
        runs.push(run);
    }
    runs
}

/// The exercise at `place`: whole pieces up to about [`EXERCISE_CHARS`], at least one. A place
/// past its chapter goes on with the next one; `None` past the end of the book.
pub fn part(book: &Book, place: BookPlace, typeable: &impl Fn(char) -> bool) -> Option<Part> {
    let mut place = place;
    loop {
        let chapter = book.chapters.get(place.chapter)?;
        let all = pieces(chapter, typeable);
        if place.piece >= all.len() {
            place = BookPlace { chapter: place.chapter + 1, piece: 0 };
            continue;
        }
        let mut text = String::new();
        let mut length = 0;
        let mut end = place.piece;
        while end < all.len() && (end == place.piece || length + all[end].chars().count() <= EXERCISE_CHARS) {
            length += all[end].chars().count();
            draw_paragraph(&mut text, &all[end]);
            end += 1;
        }
        let next = if end < all.len() {
            Some(BookPlace { chapter: place.chapter, piece: end })
        } else if place.chapter + 1 < book.chapters.len() {
            Some(BookPlace { chapter: place.chapter + 1, piece: 0 })
        } else {
            None
        };
        return Some(Part {
            text,
            next,
            chapter: place.chapter,
            chapter_title: chapter.title.clone(),
            chapters: book.chapters.len(),
            percent: 100 * place.piece / all.len().max(1),
        });
    }
}

/// The exercise of the book being read, or what to do first, as a text to type.
pub fn current_part(books: &BooksProgress, typeable: &impl Fn(char) -> bool) -> Result<(Arc<Book>, Part), String> {
    let Some(folder) = books.folder.as_deref() else {
        return Err("choose a books folder in the settings then a book in the lessons".into());
    };
    let Some(file) = books.current.as_deref() else {
        return Err("choose a book in the lessons".into());
    };
    let book = open(folder, file).map_err(|e| {
        log::warn!("{e}");
        "this book could not be read choose another one in the lessons".to_string()
    })?;
    let part = part(&book, books.place(), typeable).ok_or_else(|| "you finished this book choose another one in the lessons".to_string())?;
    Ok((book, part))
}

// The reading of the files, on the platforms with files.

/// The books of the folder by the time it was looked through, the titles of the files by their
/// time, the book read last.
#[derive(Default)]
struct Cache {
    catalog: Option<(String, std::time::Instant, Vec<BookFile>)>,
    titles: Option<BTreeMap<std::path::PathBuf, (std::time::SystemTime, String, String)>>,
    book: Option<(String, Arc<Book>)>,
}

/// The folder is looked through again after this many seconds, for the books added to it.
const RESCAN_SECONDS: u64 = 10;

static CACHE: Mutex<Cache> = Mutex::new(Cache { catalog: None, titles: None, book: None });

/// How deep the books are looked for under the folder: a Calibre library keeps them in
/// `Author/Title (id)/`.
const MAX_DEPTH: usize = 4;

/// The `.epub` and `.txt` files under a folder, `depth` levels of folders down.
#[cfg(not(target_arch = "wasm32"))]
fn book_files(dir: &std::path::Path, depth: usize) -> Vec<std::path::PathBuf> {
    let mut files = Vec::new();
    let Ok(entries) = std::fs::read_dir(dir) else {
        return files;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let Ok(kind) = entry.file_type() else {
            continue;
        };
        if kind.is_dir() {
            if depth > 0 && !entry.file_name().to_string_lossy().starts_with('.') {
                files.extend(book_files(&path, depth - 1));
            }
        } else if path.extension().is_some_and(|e| e.eq_ignore_ascii_case("epub") || e.eq_ignore_ascii_case("txt")) {
            files.push(path);
        }
    }
    files
}

/// The books of the folder and its folders, by title.
#[cfg(not(target_arch = "wasm32"))]
pub fn catalog(folder: &str) -> Vec<BookFile> {
    let mut cache = CACHE.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((f, at, books)) = &cache.catalog
        && f == folder
        && at.elapsed().as_secs() < RESCAN_SECONDS
    {
        return books.clone();
    }
    let mut titles = cache.titles.take().unwrap_or_default();
    let mut books = Vec::new();
    let root = std::path::Path::new(folder);
    for path in book_files(root, MAX_DEPTH) {
        let file = path.strip_prefix(root).unwrap_or(&path).to_string_lossy().to_string();
        let Ok(modified) = std::fs::metadata(&path).and_then(|m| m.modified()) else {
            continue;
        };
        let (title, author) = match titles.get(&path) {
            Some((at, title, author)) if *at == modified => (title.clone(), author.clone()),
            _ => {
                let is_epub = path.extension().is_some_and(|e| e.eq_ignore_ascii_case("epub"));
                let read = if is_epub {
                    std::fs::read(&path).ok().and_then(|bytes| epub::metadata(&bytes).ok()).map(|(title, author, _)| (title, author))
                } else {
                    std::fs::read(&path).ok().map(|bytes| txt::metadata(&String::from_utf8_lossy(&bytes)))
                };
                let Some((title, author)) = read else {
                    continue;
                };
                titles.insert(path.clone(), (modified, title.clone(), author.clone()));
                (title, author)
            }
        };
        let stem = path.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
        let title = if title.is_empty() { stem } else { title };
        books.push(BookFile { file, title, author });
    }
    cache.titles = Some(titles);
    books.sort_by_key(|b| b.title.to_lowercase());
    cache.catalog = Some((folder.to_string(), std::time::Instant::now(), books.clone()));
    books
}

#[cfg(target_arch = "wasm32")]
pub fn catalog(_folder: &str) -> Vec<BookFile> {
    Vec::new()
}

/// A book of the folder, read once.
#[cfg(not(target_arch = "wasm32"))]
pub fn open(folder: &str, file: &str) -> Result<Arc<Book>, String> {
    let path = std::path::Path::new(folder).join(file);
    let key = path.to_string_lossy().to_string();
    let mut cache = CACHE.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((k, book)) = &cache.book
        && *k == key
    {
        return Ok(book.clone());
    }
    let bytes = std::fs::read(&path).map_err(|e| format!("{file}: {e}"))?;
    let book = if file.to_lowercase().ends_with(".epub") {
        epub::read(&bytes)?
    } else {
        txt::read(&String::from_utf8_lossy(&bytes))
    };
    if book.chapters.is_empty() {
        return Err(format!("{file}: no chapters found"));
    }
    let book = Arc::new(book);
    cache.book = Some((key, book.clone()));
    Ok(book)
}

#[cfg(target_arch = "wasm32")]
pub fn open(_folder: &str, file: &str) -> Result<Arc<Book>, String> {
    Err(format!("{file}: the books are read in the app on a computer"))
}

/// The paragraphs of Project Gutenberg's header and license left out: between its "*** START OF"
/// and "*** END OF" lines when they are there.
fn without_gutenberg(paragraphs: Vec<String>) -> Vec<String> {
    let start = paragraphs.iter().position(|p| p.contains("*** START OF") || p.contains("***START OF"));
    let end = paragraphs.iter().position(|p| p.contains("*** END OF") || p.contains("***END OF"));
    match (start, end) {
        (Some(s), Some(e)) if s < e => paragraphs[s + 1..e].to_vec(),
        (Some(s), None) => paragraphs[s + 1..].to_vec(),
        (None, Some(e)) => paragraphs[..e].to_vec(),
        _ => paragraphs,
    }
}

/// A chapter has some text: the entries of a table of contents, a title page, do not.
fn has_text(chapter: &Chapter) -> bool {
    chapter.paragraphs.iter().map(|p| p.chars().count()).sum::<usize>() >= 300
}

/// The text of an XHTML document, as the HTML of an epub has it.
mod xhtml {
    /// The text of a fragment: the tags left out, the entities decoded, the spaces collapsed.
    pub fn text(fragment: &str) -> String {
        let mut out = String::new();
        let mut rest = fragment;
        while let Some(lt) = rest.find('<') {
            out.push_str(&decode(&rest[..lt]));
            let Some(gt) = rest[lt..].find('>') else {
                rest = "";
                break;
            };
            let tag = &rest[lt + 1..lt + gt];
            // A line break is a space; the other tags nothing.
            if tag.starts_with("br") {
                out.push(' ');
            }
            rest = &rest[lt + gt + 1..];
        }
        out.push_str(&decode(rest));
        out.split_whitespace().collect::<Vec<_>>().join(" ")
    }

    /// The text of a block of code: the tags left out, the entities decoded, the lines and their
    /// spaces kept, the empty lines around it left out.
    pub fn code(fragment: &str) -> String {
        let mut out = String::new();
        let mut rest = fragment;
        while let Some(lt) = rest.find('<') {
            out.push_str(&decode(&rest[..lt]));
            let Some(gt) = rest[lt..].find('>') else {
                rest = "";
                break;
            };
            if rest[lt + 1..lt + gt].starts_with("br") {
                out.push('\n');
            }
            rest = &rest[lt + gt + 1..];
        }
        out.push_str(&decode(rest));
        let lines: Vec<&str> = out.lines().map(|l| l.trim_end()).collect();
        let first = lines.iter().position(|l| !l.is_empty()).unwrap_or(lines.len());
        let last = lines.iter().rposition(|l| !l.is_empty()).map_or(first, |i| i + 1);
        lines[first..last].join("\n")
    }

    pub fn decode(s: &str) -> String {
        if !s.contains('&') {
            return s.to_string();
        }
        let mut out = String::new();
        let mut rest = s;
        while let Some(amp) = rest.find('&') {
            out.push_str(&rest[..amp]);
            let after = &rest[amp + 1..];
            let Some(semi) = after.find(';').filter(|i| *i <= 10) else {
                out.push('&');
                rest = after;
                continue;
            };
            let name = &after[..semi];
            let c = match name {
                "amp" => Some('&'),
                "lt" => Some('<'),
                "gt" => Some('>'),
                "quot" => Some('"'),
                "apos" => Some('\''),
                "nbsp" => Some(' '),
                "mdash" => Some('—'),
                "ndash" => Some('–'),
                "hellip" => Some('…'),
                "lsquo" => Some('‘'),
                "rsquo" => Some('’'),
                "ldquo" => Some('“'),
                "rdquo" => Some('”'),
                _ => name
                    .strip_prefix("#x")
                    .or_else(|| name.strip_prefix("#X"))
                    .and_then(|h| u32::from_str_radix(h, 16).ok())
                    .or_else(|| name.strip_prefix('#').and_then(|d| d.parse().ok()))
                    .and_then(char::from_u32),
            };
            match c {
                Some(c) => out.push(c),
                None => out.push_str(&rest[amp..amp + semi + 2]),
            }
            rest = &after[semi + 1..];
        }
        out.push_str(rest);
        out
    }

    /// The value of an attribute in a start tag.
    pub fn attribute<'a>(tag: &'a str, name: &str) -> Option<&'a str> {
        let mut from = 0;
        while let Some(i) = tag[from..].find(name) {
            let at = from + i;
            let before = tag[..at].chars().last();
            let after = &tag[at + name.len()..];
            if before.is_some_and(|c| c.is_whitespace())
                && let Some(value) = after.trim_start().strip_prefix('=')
            {
                let value = value.trim_start();
                let quote = value.chars().next()?;
                if quote == '"' || quote == '\'' {
                    let end = value[1..].find(quote)?;
                    return Some(&value[1..1 + end]);
                }
            }
            from = at + name.len();
        }
        None
    }

    /// The start tags named `name` with what follows them up to their end tag, not nested.
    pub fn elements<'a>(doc: &'a str, name: &str) -> Vec<(&'a str, &'a str)> {
        elements_at(doc, name).into_iter().map(|(_, tag, body)| (tag, body)).collect()
    }

    /// [`elements`] with the place of each in the document.
    pub fn elements_at<'a>(doc: &'a str, name: &str) -> Vec<(usize, &'a str, &'a str)> {
        let mut found = Vec::new();
        let open = format!("<{name}");
        let close = format!("</{name}>");
        let mut rest = doc;
        while let Some(i) = rest.find(&open) {
            let after = &rest[i + open.len()..];
            // `<p` must not be `<pre`.
            if !after.starts_with(|c: char| c.is_whitespace() || c == '>' || c == '/') {
                rest = after;
                continue;
            }
            let Some(gt) = after.find('>') else {
                break;
            };
            let tag = &after[..gt];
            let body_start = &after[gt + 1..];
            let at = doc.len() - rest.len() + i;
            if tag.ends_with('/') {
                found.push((at, tag, ""));
                rest = body_start;
                continue;
            }
            let Some(end) = body_start.find(&close) else {
                break;
            };
            found.push((at, tag, &body_start[..end]));
            rest = &body_start[end + close.len()..];
        }
        found
    }

    /// The footnote references (`<a ... epub:type="noteref">1</a>`) left out.
    pub fn without_noterefs(doc: &str) -> String {
        let mut out = String::new();
        let mut rest = doc;
        while let Some(i) = rest.find("<a ") {
            let Some(gt) = rest[i..].find('>') else {
                break;
            };
            let tag = &rest[i..i + gt];
            if tag.contains("noteref") {
                out.push_str(&rest[..i]);
                match rest[i..].find("</a>") {
                    Some(end) => rest = &rest[i + end + 4..],
                    None => rest = "",
                }
            } else {
                out.push_str(&rest[..i + gt + 1]);
                rest = &rest[i + gt + 1..];
            }
        }
        out.push_str(rest);
        out
    }
}

/// The epub files: a zip of XHTML documents read in the order of the spine of the package.
mod epub {
    use super::{Book, Chapter, has_text, without_gutenberg, xhtml};

    /// The sections of the front and back matter of Standard Ebooks and the others, by their
    /// `epub:type`.
    const SKIPPED: [&str; 14] = [
        "frontmatter",
        "backmatter",
        "titlepage",
        "halftitlepage",
        "imprint",
        "colophon",
        "copyright-page",
        "toc",
        "loi",
        "endnotes",
        "cover",
        "dedication",
        "epigraph",
        "acknowledgments",
    ];

    #[cfg(not(target_arch = "wasm32"))]
    fn archive(bytes: &[u8]) -> Result<zip::ZipArchive<std::io::Cursor<&[u8]>>, String> {
        zip::ZipArchive::new(std::io::Cursor::new(bytes)).map_err(|e| format!("not an epub: {e}"))
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn entry(archive: &mut zip::ZipArchive<std::io::Cursor<&[u8]>>, name: &str) -> Result<String, String> {
        use std::io::Read;
        let mut file = archive.by_name(name).map_err(|e| format!("{name}: {e}"))?;
        let mut text = String::new();
        file.read_to_string(&mut text).map_err(|e| format!("{name}: {e}"))?;
        Ok(text)
    }

    /// The package document: its path and its text.
    #[cfg(not(target_arch = "wasm32"))]
    fn package(archive: &mut zip::ZipArchive<std::io::Cursor<&[u8]>>) -> Result<(String, String), String> {
        let container = entry(archive, "META-INF/container.xml")?;
        let path = xhtml::elements(&container, "rootfile")
            .into_iter()
            .find_map(|(tag, _)| xhtml::attribute(tag, "full-path"))
            .ok_or("no package in META-INF/container.xml")?
            .to_string();
        let opf = entry(archive, &path)?;
        Ok((path, opf))
    }

    fn dc(opf: &str, name: &str) -> String {
        xhtml::elements(opf, &format!("dc:{name}")).first().map(|(_, body)| xhtml::text(body)).unwrap_or_default()
    }

    /// The title, the author and the language.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn metadata(bytes: &[u8]) -> Result<(String, String, Option<String>), String> {
        let mut archive = archive(bytes)?;
        let (_, opf) = package(&mut archive)?;
        let language = Some(dc(&opf, "language")).filter(|l| !l.is_empty());
        Ok((dc(&opf, "title"), dc(&opf, "creator"), language))
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn read(bytes: &[u8]) -> Result<Book, String> {
        let mut archive = archive(bytes)?;
        let (opf_path, opf) = package(&mut archive)?;
        let base = opf_path.rsplit_once('/').map(|(dir, _)| format!("{dir}/")).unwrap_or_default();
        let manifest: Vec<(String, String)> = xhtml::elements(&opf, "item")
            .into_iter()
            .filter_map(|(tag, _)| Some((xhtml::attribute(tag, "id")?.to_string(), xhtml::attribute(tag, "href")?.to_string())))
            .collect();
        let mut documents = Vec::new();
        for (tag, _) in xhtml::elements(&opf, "itemref") {
            let Some(idref) = xhtml::attribute(tag, "idref") else {
                continue;
            };
            if xhtml::attribute(tag, "linear") == Some("no") {
                continue;
            }
            if let Some((_, href)) = manifest.iter().find(|(id, _)| id == idref) {
                let href = xhtml::decode(href).replace("%20", " ");
                if let Ok(doc) = entry(&mut archive, &format!("{base}{href}")) {
                    documents.push(doc);
                }
            }
        }
        let chapters = chapters(&documents);
        let language = Some(dc(&opf, "language")).filter(|l| !l.is_empty());
        Ok(Book { title: dc(&opf, "title"), author: dc(&opf, "creator"), language, chapters })
    }

    /// The chapters of the documents of the spine: one per document with text, the front and back
    /// matter left out, and Gutenberg's header and license.
    pub fn chapters(documents: &[String]) -> Vec<Chapter> {
        let mut chapters = Vec::new();
        for doc in documents {
            let body = doc.find("<body").map_or(doc.as_str(), |i| &doc[i..]);
            // The types of the body and of its first section say what the document is.
            let tag_of = |name: &str| body.find(&format!("<{name}")).and_then(|i| body[i..].find('>').map(|g| &body[i..i + g]));
            let types = ["body", "section"]
                .iter()
                .filter_map(|name| tag_of(name).and_then(|tag| xhtml::attribute(tag, "epub:type")))
                .collect::<Vec<_>>()
                .join(" ");
            if types.split_whitespace().any(|t| SKIPPED.contains(&t)) && !types.contains("bodymatter") && !types.contains("chapter") {
                continue;
            }
            let body = xhtml::without_noterefs(body);
            let title = ["h1", "h2", "h3", "h4"]
                .iter()
                .find_map(|h| xhtml::elements(&body, h).first().map(|(_, b)| xhtml::text(b)).filter(|t| !t.is_empty()))
                .unwrap_or_default();
            // The paragraphs and the code, in their order.
            let mut blocks: Vec<(usize, String)> =
                xhtml::elements_at(&body, "p").into_iter().map(|(at, _, b)| (at, xhtml::text(b))).collect();
            blocks.extend(xhtml::elements_at(&body, "pre").into_iter().map(|(at, _, b)| (at, xhtml::code(b))));
            blocks.sort_by_key(|(at, _)| *at);
            let paragraphs: Vec<String> = blocks.into_iter().map(|(_, b)| b).filter(|p| !p.trim().is_empty()).collect();
            let paragraphs = without_gutenberg(paragraphs);
            let chapter = Chapter { title, paragraphs };
            if has_text(&chapter) {
                chapters.push(chapter);
            }
        }
        // Untitled documents (a Gutenberg book in a few files) get their number.
        for (i, chapter) in chapters.iter_mut().enumerate() {
            if chapter.title.is_empty() {
                chapter.title = format!("Part {}", i + 1);
            }
        }
        chapters
    }
}

/// The plain text files of Project Gutenberg: paragraphs between empty lines, the chapters at
/// their headings.
mod txt {
    use super::{Book, Chapter, has_text, without_gutenberg};

    /// The title and the author of Gutenberg's header, "Title: ..." and "Author: ...".
    pub fn metadata(text: &str) -> (String, String) {
        let field = |name: &str| {
            text.lines()
                .take(80)
                .find_map(|l| l.trim().strip_prefix(name).map(|v| v.trim().to_string()))
                .unwrap_or_default()
        };
        (field("Title:"), field("Author:"))
    }

    /// A short paragraph that starts a chapter: "CHAPTER I.", "Chapter 12", "Hoofdstuk III",
    /// "BOOK ONE", "I.".
    fn is_heading(paragraph: &str) -> bool {
        let p = paragraph.trim();
        if p.chars().count() > 60 {
            return false;
        }
        let lower = p.to_lowercase();
        let mut words = lower.split_whitespace();
        let first = words.next().unwrap_or("");
        let roman = |w: &str| {
            let w = w.trim_end_matches(['.', ':']);
            !w.is_empty() && w.chars().all(|c| "ivxlcdm".contains(c))
        };
        match first {
            "chapter" | "hoofdstuk" | "book" | "boek" | "part" | "deel" | "letter" | "stave" => words.next().is_some(),
            w => roman(w) && words.next().is_none(),
        }
    }

    pub fn read(text: &str) -> Book {
        let (title, author) = metadata(text);
        let text = text.trim_start_matches('\u{feff}').replace("\r\n", "\n");
        let paragraphs: Vec<String> = text
            .split("\n\n")
            .map(|p| p.split_whitespace().collect::<Vec<_>>().join(" "))
            .filter(|p| !p.is_empty())
            .collect();
        let paragraphs = without_gutenberg(paragraphs);
        let mut chapters: Vec<Chapter> = Vec::new();
        let mut current = Chapter { title: String::new(), paragraphs: Vec::new() };
        for p in paragraphs {
            if is_heading(&p) {
                chapters.push(std::mem::replace(&mut current, Chapter { title: p, paragraphs: Vec::new() }));
            } else {
                current.paragraphs.push(p);
            }
        }
        chapters.push(current);
        // The contents and the title page are chapters without text, the text before the first
        // chapter too when there are chapters.
        let titled = chapters.iter().filter(|c| !c.title.is_empty() && has_text(c)).count();
        let mut chapters: Vec<Chapter> = chapters.into_iter().filter(|c| has_text(c) && (titled == 0 || !c.title.is_empty())).collect();
        // No headings: parts of some fifty paragraphs.
        if titled == 0 {
            let all: Vec<String> = chapters.drain(..).flat_map(|c| c.paragraphs).collect();
            chapters = all
                .chunks(50)
                .enumerate()
                .map(|(i, ps)| Chapter { title: format!("Part {}", i + 1), paragraphs: ps.to_vec() })
                .collect();
        }
        Book { title, author, language: None, chapters }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn long(word: &str) -> String {
        format!("{} end.", vec![word; 70].join(" "))
    }

    #[test]
    fn the_language_comes_from_the_words() {
        let dutch = "'Mag ik u voorstellen, de heer Dirk Struan?' zei Longstaff in het Engels. De aartshertog stak zijn hand uit, glimlachte en zei in een Engels met slechts een licht accent. Ik hoopte al dat ik het voorrecht zou hebben u te ontmoeten. En ik verheug me erop wat te babbelen en u over mezelf te vertellen, als u dat interesseert. Hij glimlachte naar Longstaff. Ik verzeker u dat ik zijne hoogheid de tsaar op de hoogte zal stellen. Nu ik het genoegen had u te ontmoeten zal ik mij terugtrekken en u weer aan uw staatszaken laten. Het is allemaal heel informeel. De deur ging open en een hofmeester trad binnen met de champagne. Hij hield het blad voor de heer. Het was een eer voor hem, maar hij zei niet wat hij dacht.";
        assert_eq!(text_language(std::iter::once(dutch)), Some("nl"));
        let english = "It was the best of times, it was the worst of times, it was the age of wisdom, it was the age of foolishness, it was the epoch of belief, it was the epoch of incredulity, it was the season of Light, it was the season of Darkness, it was the spring of hope, it was the winter of despair, we had everything before us, we had nothing before us, and he said that the king was with his men at the gate, but they had not seen her.";
        assert_eq!(text_language(std::iter::once(english)), Some("en"));
        assert_eq!(text_language(std::iter::once("Tai-Pan")), None);
    }

    #[test]
    fn a_gutenberg_text_in_chapters() {
        let text = format!(
            "Title: A Tale\r\nAuthor: Someone\r\n\r\n*** START OF THE PROJECT GUTENBERG EBOOK A TALE ***\r\n\r\nContents\r\n\r\nCHAPTER I.\r\n\r\nCHAPTER II.\r\n\r\nCHAPTER I.\r\n\r\n{}\r\n\r\n{}\r\n\r\nCHAPTER II.\r\n\r\n{}\r\n\r\n*** END OF THE PROJECT GUTENBERG EBOOK ***\r\n\r\nThe license.",
            long("one"),
            long("two"),
            long("three")
        );
        let book = txt::read(&text);
        assert_eq!((book.title.as_str(), book.author.as_str()), ("A Tale", "Someone"));
        assert_eq!(book.chapters.len(), 2);
        assert_eq!(book.chapters[0].title, "CHAPTER I.");
        assert_eq!(book.chapters[0].paragraphs.len(), 2);
        assert!(book.chapters[1].paragraphs[0].starts_with("three"));
    }

    #[test]
    fn an_epub_without_its_front_and_back_matter() {
        let doc = |types: &str, title: &str, text: &str| {
            format!(
                "<?xml version=\"1.0\"?><html><head><title>x</title></head><body epub:type=\"{types}\"><section id=\"c\" epub:type=\"chapter\"><h2 epub:type=\"ordinal\">{title}</h2><p>{text}<a href=\"n.xhtml#1\" id=\"r1\" epub:type=\"noteref\">1</a></p><p>Caf&#233; &amp; &#x201c;more&#x201d;&#8212;so</p></section></body></html>"
            )
        };
        let front = "<html><body epub:type=\"frontmatter\"><section epub:type=\"titlepage\"><h1>Title</h1><p>By someone</p></section></body></html>".to_string();
        let colophon = format!("<html><body epub:type=\"backmatter\"><section epub:type=\"colophon\"><p>{}</p></section></body></html>", long("colophon"));
        let chapters = epub::chapters(&[front, doc("bodymatter z3998:fiction", "I", &long("Itself")), colophon]);
        assert_eq!(chapters.len(), 1);
        assert_eq!(chapters[0].title, "I");
        assert!(chapters[0].paragraphs[0].ends_with("end."), "{}", chapters[0].paragraphs[0]);
        assert_eq!(chapters[0].paragraphs[1], "Café & “more”—so");
    }

    #[test]
    fn the_parts_follow_each_other_to_the_end() {
        let chapter = |n: usize| Chapter { title: format!("Chapter {n}"), paragraphs: vec![long("word"); 4] };
        let book = Book { title: "B".into(), author: "A".into(), language: None, chapters: vec![chapter(1), chapter(2)] };
        let typeable = |c: char| c.is_ascii_graphic();
        let mut place = BookPlace::default();
        let mut texts = Vec::new();
        while let Some(part) = part(&book, place, &typeable) {
            assert!(part.text.ends_with('\n'));
            texts.push(part.text);
            match part.next {
                Some(next) => place = next,
                None => break,
            }
        }
        let all = texts.concat();
        // Every piece once: the titles and the paragraphs, cut in pieces.
        assert_eq!(all.matches("Chapter 1").count(), 1);
        assert_eq!(all.matches("Chapter 2").count(), 1);
        assert_eq!(all.matches("end.").count(), 8);
        assert!(texts.iter().all(|t| t.chars().count() <= EXERCISE_CHARS + PIECE_CHARS + 20));
        // A place past the end of a chapter goes on with the next one.
        let next = part(&book, BookPlace { chapter: 0, piece: 99 }, &typeable).unwrap();
        assert!(next.text.starts_with("Chapter 2"));
        assert!(part(&book, BookPlace { chapter: 5, piece: 0 }, &typeable).is_none());
    }

    #[test]
    fn long_paragraphs_are_cut_after_a_sentence() {
        let paragraph = "First sentence here. ".repeat(30);
        let pieces = cut(paragraph.trim(), PIECE_CHARS);
        assert!(pieces.len() > 1);
        assert!(pieces.iter().all(|p| p.ends_with('.') && p.chars().count() <= PIECE_CHARS));
    }

    /// `CLAUDRALINGO_BOOKS=<folder> cargo test --lib read_the_books -- --ignored --nocapture`
    /// prints the chapters and the first part of each book of a folder.
    #[test]
    #[ignore]
    fn read_the_books() {
        let folder = std::env::var("CLAUDRALINGO_BOOKS").expect("CLAUDRALINGO_BOOKS");
        for book in catalog(&folder) {
            let read = open(&folder, &book.file).expect("a book");
            println!("{} | {} | {} | {:?} | {} chapters", book.file, read.title, read.author, read.language, read.chapters.len());
            for chapter in read.chapters.iter().take(3).chain(read.chapters.last()) {
                println!("  {} ({} paragraphs): {:.80}", chapter.title, chapter.paragraphs.len(), chapter.paragraphs.first().map_or("", |p| p.as_str()));
            }
            let first = part(&read, BookPlace::default(), &|c: char| c.is_ascii_graphic() || c == 'é').expect("a part");
            println!("  first part, {}%:\n{}", first.percent, first.text);
            // The first code, at its place.
            let typeable = |c: char| c.is_ascii_graphic() || c == 'é';
            let code = read.chapters.iter().enumerate().find_map(|(c, chapter)| {
                pieces(chapter, &typeable).iter().position(|p| p.contains('\n')).map(|p| BookPlace { chapter: c, piece: p })
            });
            if let Some(place) = code {
                let at = part(&read, place, &typeable).expect("a part");
                println!("  first code at {place:?}, {}% of the book:\n{}", percent(&read, place, &typeable), at.text);
            }
        }
    }
}
