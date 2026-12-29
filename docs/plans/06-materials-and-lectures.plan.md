# Implementation plan: Section 6, Materials and lectures

The one plan for this section. It has 2 parts, built in this order. Finish one part, run its checks and commit before starting the next.

| Part | What works after it |
|---|---|
| [06a The library](#part-06a-the-library) | Search every slide and file, down to the slide number |
| [06b Lectures and their slides](#part-06b-lectures-and-their-slides) | Each lecture shows its slides, reading and topic |

Inside a part, "this plan" means that part, and "Task 3" means that part's Task 3. A task in another part is written with its label, such as "06a, Task 3".

## Needs the user

### For part 06a
| # | Decision | Default until you say otherwise |
|---|---|---|
| 1 | How much disk space may course files take? | 4 GB for files, which is up to 8 GB with the backup copy. Below 10 GB free on the disk, nothing is downloaded by itself. The PC had 33 GB free on 2026-12-26. |
| 2 | Search by meaning needs a second model (`ollama pull nomic-embed-text`, 274 MB). Do you want it? | Off. Search by words works without it. |
| 3 | Largest file fetched without asking | 50 MB. Up to 100 MB with a tap. Videos and audio never. |

### For part 06b
| # | Decision | Default until you say otherwise |
|---|---|---|
| 1 | The result of test 0B | The plan is written for "7 or more". The table below says what falls away. |
| 2 | "Lecture 12" alone is not enough for "confirmed" until the count was checked once in that part of the semester, by a date or by your tap | Strict. In a trial a looser rule marked wrong files as confirmed. It costs you one or two taps for each course. |
| 3 | After a cancelled class, all later topics move one class on | Yes, marked "moved by the app", with [That topic was skipped] |

## Part 06a: The library
### Summary
Every slide deck, document, page and link of every followed course in one place, with the text inside it searchable down to the slide. Own notes can be added, recordings are linked, and what is new is marked. This part is useful without any matching. [06b](#part-06b-lectures-and-their-slides) then connects the files to lectures.

### User Story
As a student, I want to type "entropy" and get the exact slide, so that I don't open twelve files to find it.

### Problem -> Solution
Files are spread over modules, pages and announcements, and Canvas doesn't show which slide says what -> one list and one search box, with the slide number.

### Metadata
- **Complexity**: Large (about 30 small files)
- **Source PRD**: [docs/prd/06-materials-and-lectures.md](../prd/06-materials-and-lectures.md): S6-01 to S6-07
- **Needs first**: [01b](01-canvas-connection.plan.md#part-01b-canvas-connection), [02a](02-course-knowledge.plan.md#part-02a-reading-documents), [02b](02-course-knowledge.plan.md#part-02b-facts-corrections-and-the-calendar-link), [02c](02-course-knowledge.plan.md#part-02c-syllabus-review-hidden-deadlines-and-coverage)
- **Part 9 proofs**: none are assigned to Section 6

### What Section 0 decides
| Result | What changes here |
|---|---|
| 0A: files can't be read at all | No downloads. The library lists names and links, and searches the text of pages and uploads. |
| 0A: the Files page is hidden | Nothing. 01b already collects files from modules and links. |
| 0B: any result | Nothing. All of 06a is built in every case. |
| 0A: how recordings are linked | The list of hosts in Task 6 |

### UX Design
```
LIBRARY   [ entropy                      ] [All courses v]        BIO 101   Library
Chem 110                                                          NEW SINCE MON OCT 5 (2)
  Ch5_10-05.pptx, slide 7                                          Ch5_10-05.pptx     42 slides   Oct 5
  "...the [entropy] of the system rises when..."                   Lab 2 - Titration  text not read yet
  [Show slide]  [Open in Canvas]                                  ALL   Slides  Documents  Pages  Links  Recordings  My files
  Lecture 4.pdf, page 12                                           Week 6
  "...[Entropy] and free energy..."                                  Ch5_10-05.pptx   [Open in Canvas]
No result has all the words? "Closest" results say so.               Recording Oct 6  zoom.us, not read
                                                                   [Add my own file]
```
| Touchpoint | Behavior |
|---|---|
| Library (new place in the menu) | Search first, then all courses with their number of new files |
| Course page | New "Library" part: new files, then all by module, filters by kind |
| A file | Text by slide or page, PDF pages drawn, [Open in Canvas], [Save a copy], problems in words |
| Settings, Storage | Space used by course, the limit, [Remove originals of this course] |

### Mandatory Reading
[Part 01b](01-canvas-connection.plan.md#part-01b-canvas-connection): RECORD_SHAPE, Task 9. [Part 02a](02-course-knowledge.plan.md#part-02a-reading-documents): PARSED_DOCUMENT, Tasks 1 and 2, AI_BOUNDARY. [Part 02c](02-course-knowledge.plan.md#part-02c-syllabus-review-hidden-deadlines-and-coverage): the upload route, `DocumentText.tsx`. [Part 01a](01-canvas-connection.plan.md#part-01a-foundation): all patterns. `docs/prd/06-materials-and-lectures.md`.

### External Documentation
Checked 2026-12-26, crates 2026-12-27. "Tried" means a throwaway JavaScript script with SQLite 3.50.0, not the app. The app ships SQLite 3.55 inside `rusqlite`.

| Topic | Source | Key takeaway |
|---|---|---|
| Full-text search | [FTS5](https://www.sqlite.org/fts5.html) | Switched on in the SQLite that `rusqlite` brings ([build.rs](https://github.com/rusqlite/rusqlite/blob/master/libsqlite3-sys/build.rs)). `unicode61` keeps letters and numbers, drops the rest. `porter` makes "membrane" find "membranes". `UNINDEXED` columns are stored, not searched. In a search, `"` around each word switches off its special meaning, and `*` must stand outside the quotes. |
| Its helper tables | [table_list](https://www.sqlite.org/pragma.html#pragma_table_list) | They have the type `shadow`. 01a's `owner_id` test leaves them out. |
| Row numbers | [VACUUM](https://www.sqlite.org/lang_vacuum.html) | May change rowids of tables without an `INTEGER PRIMARY KEY`, and our backup uses `VACUUM INTO`. So the search table keeps its own text and never points at the rowid of another table. Tried: the copy still finds everything. |
| PowerPoint files | [Structure](https://learn.microsoft.com/en-us/office/open-xml/presentation/structure-of-a-presentationml-document) | A ZIP. `sldIdLst` in `ppt/presentation.xml` gives the order, by relationship id. Each slide is its own XML part, notes are another. The number in a file name is **not** the slide number. |
| ZIP and XML | [`zip`](https://docs.rs/zip/latest/zip/), [`quick-xml`](https://docs.rs/quick-xml/latest/quick_xml/) | Same two as for Word (02a). `zip` promises no protection against bombs, so bytes are counted by us. |
| Free space | [GetDiskFreeSpaceExW](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-getdiskfreespaceexw) | Windows only, so it is `Platform.free_bytes` (01a, PLATFORM), written in `src-tauri` |
| Vectors | [Ollama embed](https://docs.ollama.com/api/embed) | `POST /api/embed`, `input` may be a list, answers have length 1. `truncate` is true by default, so it is set to false. |
| Model for meaning | [nomic-embed-text](https://ollama.com/library/nomic-embed-text), [card](https://huggingface.co/nomic-ai/nomic-embed-text-v1.5) | 274 MB, 2K tokens, 768 numbers for each text, Apache-2.0. Texts start with `search_document: `, questions with `search_query: `. |

### Chosen libraries
| Library | For | Why |
|---|---|---|
| `zip` (there since 02a) | Opening the file | One part is opened by its exact name, and never written to disk under its own name, so `..` and absolute names do nothing. We read at most the allowed bytes, whatever the header claims. |
| `quick-xml` (there since 02a) | Reading the XML | Reads event by event. A `DOCTYPE` is an event of its own, and we refuse the file. |

`pdfium-render` is already there from 02a. It also draws the pages. No search library and no vector database: SQLite does the first, and 40 lines do the second.

### Patterns to Mirror
From the earlier plans, planned and not yet real code: REPOSITORY_PATTERN, MIGRATION_PATTERN, SERVICE_AND_ROUTE_PATTERN, JOB_PATTERN, ACTIVITY_PATTERN, TEST_STRUCTURE (01a), IMPORT_PATTERN (01b), PARSED_DOCUMENT, AI_BOUNDARY (02a). This plan adds two, also **planned, not yet real code**.

#### MATERIAL
```sql
CREATE TABLE material (
  owner_id TEXT NOT NULL REFERENCES owner(id), id TEXT NOT NULL,      -- permanent. Section 6b's answers hang on it.
  course_id TEXT NOT NULL, natural_key TEXT NOT NULL,                 -- "record:<record_id>" or "link:<sha256 of the address>"
  kind TEXT NOT NULL,          -- slides | document | page | link | recording | own
  record_id TEXT,              -- null for an address that is only a link
  document_id TEXT,            -- 02a's text, once read
  title TEXT NOT NULL, file_name TEXT, web_url TEXT,                  -- web_url: Canvas or outside. Null for own files.
  module_name TEXT, module_order INTEGER, posted_on TEXT,             -- posted_on: a day in the school's zone, or null
  text_state TEXT NOT NULL,    -- waiting | ready | no_text | failed | ask_first | link_only | off
  problem TEXT, size_bytes INTEGER,
  first_seen_at TEXT NOT NULL, content_changed_at TEXT, removed_at TEXT,
  PRIMARY KEY (owner_id, id), UNIQUE (owner_id, course_id, natural_key),
  FOREIGN KEY (owner_id, course_id) REFERENCES course(owner_id, id)
) STRICT;
CREATE VIRTUAL TABLE material_text USING fts5(
  owner_id UNINDEXED, course_id UNINDEXED, material_id UNINDEXED, page_number UNINDEXED,   -- page 0 holds only the name
  name, text, tokenize = 'porter unicode61 remove_diacritics 2');
```

#### LIBRARY_CONTRACT
```rust
// crates/engine/src/materials/library.rs - how every later section reads course files. Nobody else queries material or material_text.
pub struct MaterialView {
    pub id: Id, pub course_id: Id, pub kind: MaterialKind, pub title: String, pub document_id: Option<Id>,
    pub web_url: Option<String>,         // https. Works with the PC off. None for own files.
    pub app_path: String,                // "/library/<id>". Needs the PC.
    pub page_word: PageWord, pub page_count: Option<u32>, pub posted_on: Option<Date>, pub module_name: Option<String>,   // Slide | Page
    pub text_state: TextState, pub problem: Option<String>, pub is_new: bool, pub content_changed_at: Option<Timestamp>, pub removed_at: Option<Timestamp>,
}
pub fn list_materials(db: &OwnerDb, filter: &MaterialFilter) -> Result<Vec<MaterialView>>;          // { course_id, ids }
pub fn read_material_text(db: &OwnerDb, id: &Id, pages: Option<RangeInclusive<u32>>) -> Result<Vec<PageText>>;   // { number, text, is_picture }
// crates/engine/src/materials/search.rs
pub struct SearchHit { pub material: MaterialView, pub page: Option<u32>,            // None: found in the name
    pub snippet: Vec<SnippetPiece>, pub how: FoundBy }                               // { text, is_hit };  Words | SomeWords | Meaning
pub fn search_materials(db: &OwnerDb, query: &str, course_id: Option<&Id>, limit: usize) -> Result<Vec<SearchHit>>;
```
`some_words` means that no page has all the words. Section 8 uses it for "offer the closest thing" (S8-05), and must say so.

### Files to Change
| File | Action | Justification |
|---|---|---|
| `crates/engine/migrations/0010-materials.sql` | CREATE | `material`, `material_text`, `material_visit`, `material_vector` |
| `crates/engine/src/documents/`: `read_slides.rs`, `open_zip.rs`; `read_file_child.rs`, `crates/rules/src/documents/parsed_document.rs`, `file_kind.rs` | CREATE, UPDATE | PowerPoint. `made_by` gets `slides`, `document.kind` gets `material`. |
| `crates/rules/src/materials/`: `material_kind.rs`, `recording_hosts.rs`, `search_words.rs`, `index_text.rs`, `download_order.rs` | CREATE | Pure rules |
| `crates/engine/src/materials/`: `rebuild_materials.rs`, `library.rs`, `read_job.rs`, `disk_space.rs`, `search.rs`, `uploads.rs`, `routes.rs` | CREATE | Behavior |
| `crates/engine/src/materials/meaning.rs`; `crates/engine/src/ai/embed_texts.rs` | CREATE | Task 8 only |
| `crates/engine/src/app.rs`, `crates/engine/src/core/`: `access_guard.rs`, `settings.rs`, `platform.rs`; `src-tauri/src/platform.rs` | UPDATE | Call after an import; the second upload route; `material_space_mb`, `search_by_meaning`; `free_bytes` |
| `src/web/materials/`: `LibraryPage.tsx`, `CourseLibrary.tsx`, `SearchResults.tsx`, `MaterialPage.tsx`, `PdfPage.tsx`, `AddFile.tsx`; `src/web/settings/Storage.tsx` | CREATE | Screens |
| `tests/fixtures/slides/`, `tests/engine/materials/`, `tests/rules/materials/` | CREATE | Made-up files, built by a script in the test |

### NOT Building
- S6-08 (L): handwritten notes from photos. A photo can be uploaded and seen, and says "Handwriting is not read".
- Lectures and matching (06b), summaries and questions (Section 10), chat (Section 8).
- `.ppt`, `.key`, `.odp`, `.xlsx`: listed and linked, with "This kind of file can't be read. Save it as PDF or PPTX and upload it."
- Drawing PowerPoint slides as pictures. It needs LibreOffice or a cloud service. The text and [Open in Canvas] do the job.
- Downloading recordings, transcripts, or slides from Google, OneDrive and others that need another login.

### Step-by-Step Tasks

#### 06a, Task 1: Every course file as one row (S6-01)
- **ACTION**: Write migration `0010` and `rebuild_materials.rs`, called from `after_course_imported` (02b) after the knowledge rebuild.
- **MIRROR**: MATERIAL, MIGRATION_PATTERN, REPOSITORY_PATTERN
- **IMPLEMENT**, one row for each: `file` record (`slides` if it is a presentation, or a PDF whose name or module says slides, lecture or deck; otherwise `document`); Canvas `page`; outside address in a module, page, announcement or description (`link`, or `recording` by Task 6); uploaded file (`own`). Pictures that a page embeds, and files of graded work the student handed in, are left out.
- **IMPLEMENT**, `module_name` and `module_order` come from the module's stored items, by the file's or page's id. In several modules: the first. `posted_on` is the file's date from Canvas as a day in the school's zone. Without one, the day it was first seen, but null on the first import of a course.
- **IMPLEMENT**, replaced files: the same Canvas record with a new size or date is the same row, with `content_changed_at` set and `text_state` back to `waiting`. If the old record is gone from a complete list, and a new one with the same name, course and kind arrives in the same import, the new record takes over the row. Whether Canvas gives a replaced file a new id is **unverified, confirm in 0A**. Both ways are covered.
- **IMPLEMENT**, a removed record sets `removed_at`. Row and text stay, and the screens say "No longer in Canvas".
- **GOTCHA**: only http and https addresses. The name shown for a link is its text, and the host stands next to it, because the text may lie.
- **VALIDATE**: each kind; a file in two modules; replaced with the same id, and with a new one; two files with the same name at the same time (two rows); a removed one that returns; the first import (`posted_on` null without a Canvas date); a second import that changes nothing writes nothing.

#### 06a, Task 2: Reading PowerPoint (S6-02)
- **ACTION**: Build `open_zip.rs` (02a's Word reader then uses it too) and `read_slides.rs`, run in 02a's child process.
- **MIRROR**: PARSED_DOCUMENT
- **IMPLEMENT**:
```
[Content_Types].xml must name a presentation part (pptx, ppsx, pptm). Otherwise: unsupported_file.
ppt/presentation.xml        sldIdLst -> r:id in order. Hidden slides count too, as they do in PowerPoint.
ppt/_rels/presentation.xml.rels        r:id -> part name, resolved inside the package. External ones are ignored.
each slide part    text = every a:t, joined within a:p; a:br and the end of a:p are new lines; table cells (a:tc) end with a tab
its .rels          notes_slide -> the same, added after a line "Notes:". The slide number field (a:fld type="slidenum") is left out.
                   hyperlinks -> links, http and https only
```
- **IMPLEMENT**, limits, all counted by us while reading: 100 MB file (01b), 10,000 parts, 1,000 slides, 20 MB for one XML part, 100 MB of XML in all. Only the parts above are ever unpacked. Pictures, media, macros and embedded files are never touched. Over a limit: `failed`, "This file is unusually large inside and was not read."
- **IMPLEMENT**: a `<!DOCTYPE` in any part means `failed`. Office doesn't write one.
- **IMPLEMENT**: a slide with a picture and under 20 letters and digits is `is_picture`. The file page says "Slides 3 and 9 are pictures, and their text can't be searched".
- **GOTCHA**: `slide10.xml` may be the third slide after slides were moved. Never sort by name.
- **GOTCHA**: `detect_file_kind` (02a) looks at the bytes. A web page named `Lecture.pptx` is a web page.
- **VALIDATE**, with files built in the test: three slides whose part names are out of order; a hidden slide; notes; a table; a word split into three runs; a part that claims 1 KB and unpacks to 1 GB; 50,000 empty parts; `../../x` as a part name; a `DOCTYPE` with an entity; an external relationship; a file cut in half; a password (it is not a ZIP then, and says so).

#### 06a, Task 3: Download and read, within limits (S6-02)
- **ACTION**: Build `download_order.rs` (pure), `disk_space.rs` and `read_job.rs`.
- **MIRROR**: JOB_PATTERN
- **IMPLEMENT**: one file at a time: `ensure_file` (01b), extract (02a), then text and search index in one transaction. It runs after each sync, and stops while the student or a sync uses Canvas.

| Rule | Value |
|---|---|
| Fetched by itself | PDF, PPTX, DOCX and web pages up to 50 MB, of followed courses that are not over |
| Order | Files that the student tapped; then new or changed ones of the last 14 days, newest first; then the rest, newest first. 06b puts lectures of the next 3 days before all of them. |
| Over 50 MB | `ask_first`: "62 MB. [Read it]" |
| Over 100 MB, video, audio | `link_only` |
| Course files use more than `material_space_mb` (4,000), or less than 10 GB is free | Nothing more is fetched by itself. The status line says "Course files: no more space. [Make room]". A tap on one file still works while 5 GB are free. |
| Failed | Again after 1 hour and 1 day, then only when the file changes or on [Try again] |

- **IMPLEMENT**, what really counts: the backup keeps one copy of each file on the same disk (01a), so a file takes twice its size. Settings shows both numbers. Text and index are small: 8,000 slides with 80 words each are about 10 MB.
- **IMPLEMENT**, [Remove originals of this course]: says how many files and MB, needs a second tap, and deletes only stored files that came from Canvas, are still there, and are used by nothing else. Text, index and matches stay. Own files are never deleted. A course that is over, or whose files can't be read any more, warns: "These can't be downloaded again."
- **IMPLEMENT**: when a course ends or gets locked, nothing is deleted and search still works.
- **GOTCHA**: `Platform.free_bytes` is asked before each download, not once at the start.
- **VALIDATE**: order with a table; the space limit and the free space limit, with a made-up `Platform.free_bytes`; two rows with the same content (one file, removed only when neither needs it); a file that changes while it is read; the app stopped in the middle (no half index); locked course (403 leaves the text).

#### 06a, Task 4: Search (S6-02)
- **ACTION**: Build `index_text.rs`, `search_words.rs` (pure), `search.rs`, the route and `SearchResults.tsx`.
- **MIRROR**: LIBRARY_CONTRACT
- **IMPLEMENT**, text for the index, in this order: NFKC; a word cut at the end of a line is stored joined and as written ("mem-/branes" gives `membranes mem-branes`); soft hyphens go; private-use and control characters become spaces. The text that is shown stays as it was. For names, a space is also put between letters and digits, so "ch 5" finds `Ch5_final.pptx`.
- **IMPLEMENT**, the question: NFKC, then `[\p{L}\p{N}\p{M}]+`, at most 12 words. Each goes into double quotes. The last one gets `*` **outside** the quotes if it has 3 letters or more, so results come while typing. No words: no search.
```sql
SELECT material_id, page_number, bm25(material_text, 0, 0, 0, 0, 5.0, 1.0) AS rank,
       snippet(material_text, 5, char(57344), char(57345), '…', 24) AS snippet
FROM material_text WHERE material_text MATCH :words AND owner_id = :owner_id
  AND course_id IN (SELECT value FROM json_each(:course_ids))      -- the chosen course, or all followed ones
ORDER BY rank LIMIT :limit
```
- **IMPLEMENT**: no result with all words: once more with `OR`, marked `some_words`. At most 30 results and 5 for each file, then "8 more in this file". So the query reads 500 rows, and code cuts. With 500 read, it says "more in this file" without a number. The two marks around a hit are private-use characters, which no indexed text can contain. The snippet is cut at them, and the screen gets pieces, never HTML.
- **Tried** with a throwaway table: 100 searches, one for each word on 9 difficult pages (accents, ligatures, Greek, Cyrillic, Hindi, H₂O, `C++`, 3.14, cut words). All found their page. `" OR owner_id:ben` finds nothing, and is not an error. 8,000 pages: 30 best results in under 40 ms.
- **IMPLEMENT**, [Rebuild the search] in Settings: empties `material_text` and fills it from `document_page`, in one transaction.
- **GOTCHA**: `C++` and `C#` are both searched as `c`. Chinese and Japanese are found only by whole runs of signs. Settings doesn't promise more.
- **GOTCHA**: a rare word is ranked by all pages of the owner's database, and unfollowed courses count for that rank too. They must be left out **inside** the query: filtered after `LIMIT`, 60 slides of an old course hid all 13 hits of a current one (tried).
- **VALIDATE**: the test for "Done when": for every made-up file, **every word of every slide** finds that slide. Injection texts; another owner's text never appears; after a backup and restore the same results; a slide that is gone from the new version is not found, a changed file only with its new text; a file gone from Canvas is still found, marked "No longer in Canvas".

#### 06a, Task 5: Looking at a file (S6-03)
- **ACTION**: Build `MaterialPage.tsx` and `PdfPage.tsx`.
- **IMPLEMENT**: [Open in Canvas] first (`web_url`): in the PC's normal browser from the window, in a new tab from the phone (`rel="noopener noreferrer"`). Below it our text by slide, with 02c's `DocumentText.tsx`, at the slide in the address: `/library/<id>?page=7`. The hit is marked.
- **IMPLEMENT**, PDFs also as drawn pages: `GET /api/materials/:id/pages/:number?width=` gives a PNG, drawn by PDFium in the child process of 02a (width 320 to 2,000, at most 50 million pixels). The page shows one picture at a time. It holds no script, form or link, so nothing in the PDF can act, and the screen needs no PDF code at all.
- **IMPLEMENT**, all others: text, [Open in Canvas], [Save a copy] (01b, Task 9, only in the window).
- **GOTCHA**: a child for each page costs its start time. Measure it with a 300-page file: over 500 ms, and the page after the shown one is drawn ahead. Pictures are never kept on disk or on the phone. If drawing fails, text and [Open in Canvas] remain, so S6-03 is met either way.
- **GOTCHA**: never put a course file in an `iframe`, and never send one as `text/html` from our address.
- **VALIDATE**: a PDF with a script, a form and a link to `javascript:` gives a picture and nothing else; Playwright: the console shows no policy error; page 7 from a search result; a 300-page PDF draws only what is seen; a web page course file is only downloaded; keyboard and axe as in 03b, Task 7.

#### 06a, Task 6: Recordings and outside links (S6-06, S)
- **ACTION**: Build `recording_hosts.rs`.
- **IMPLEMENT**: an address is a recording if its host is one of these or ends with "." and one of these: `panopto.com`, `panopto.eu`, `echo360.org`, `yuja.com`, `mediasite.com`, `kaltura.com`; `zoom.us` with a path starting `/rec/`; `youtube.com` and `youtu.be`. The list is from general knowledge, **unverified**, and is checked against the real links of 0A. A school's own host is added from there.
- **IMPLEMENT**: an outside address is never opened by the app, not even to look at its title. The row says "On zoom.us. The app can't read it." An outside link to slides (Google, OneDrive, Dropbox) also says "To search it, download it and add it here. [Add file]".
- **GOTCHA**: `zoom.us.example.com` is not Zoom, and `zoom.us/j/...` is a meeting, not a recording.
- **VALIDATE**: a table of addresses, those two included; a rule in `architecture.rs` that fails if this area uses `reqwest` or `open_public_url`.

#### 06a, Task 7: New files, own files (S6-04, S6-05)
- **ACTION**: Build `uploads.rs`, `AddFile.tsx`, `CourseLibrary.tsx`, `LibraryPage.tsx`.
- **IMPLEMENT**, new: `material_visit` holds for each course the moment of the last visit. A row is new if `first_seen_at` or `content_changed_at` is later. The page shows what was new when it opened, and reports that moment after 5 seconds on screen, so a reload doesn't hide it at once. The first import counts as seen. The course list shows the number.
- **IMPLEMENT**, own files: `POST /api/courses/:id/materials`, exactly like 02c's upload: `application/octet-stream`, `X-File-Name`, at most 25 MB, `detect_file_kind`, `import_records` with the `upload` source. It becomes the second exception to the JSON rule in the access guard. The `Origin` check stays.
- **IMPLEMENT**: kinds: PDF, PPTX, DOCX, text, PNG, JPEG. Attached to the course, and in 06b also to a lecture. [Remove] hides it with undo; the file goes with the next clean-up after 30 days.
- **GOTCHA**: own files have no Canvas address. They open only with the PC on, and the row says "On your PC".
- **VALIDATE**: new after a sync, after a replaced file, not after the first import; two screens open; an upload without `Origin` is refused; a program named `notes.pdf` is refused; the same file twice (one row, "You already added this").

#### 06a, Task 8: Search by meaning (S6-07, S). Built last, and can be left out
- **ACTION**: Build `embed_texts.rs` in the AI area and `meaning.rs`.
- **MIRROR**: AI_BOUNDARY
- **IMPLEMENT**: `embed_texts(texts, "document" | "question")` goes through the AI queue as "background" (a question as "now"), to the same fixed local address, with `truncate: false`, 16 texts at a time. A slide is one text; over 1,500 characters it is cut into pieces with 200 characters in common. An error for a text that is too long cuts it in half.
- **IMPLEMENT**: `material_vector`: `material_id`, `page_number`, `piece`, `model`, `vector` (768 float32 as a BLOB, 3 KB). Another model means other numbers, so a changed setting starts again.
- **IMPLEMENT**, search: compare the question with every vector of the owner in memory (a dot product, as the vectors have length 1). Tried: 8,000 slides are 25 MB and take 6 ms. Results come under the word results, titled "Similar in meaning", and only the best 5 above a limit. The limit is set with 20 questions on real slides, not guessed here.
- **IMPLEMENT**, cost, shown before it is switched on: 274 MB for the model, about 25 MB for 8,000 slides, and time on this PC, which is measured with the first 50 slides and then shown ("about 12 minutes left"). It runs only while nothing else needs the AI.
- **GOTCHA**: two models may not fit in 8 GB of video memory. Ollama then swaps them, and the next chat answer is slower. So `keep_alive` is 0 after a batch.
- **GOTCHA**: the model is mainly for English.
- **VALIDATE**: scripted vectors; switched off (no request at all); Ollama off (word search works as before); "that thing about energy spreading out" finds a slide on entropy, by hand with the real model.

### Trace table
| Requirement | Task | Test |
|---|---|---|
| S6-01 one place | 1, 7 | Each kind of record gives a row |
| S6-02 search names and text, with the number | 2, 3, 4 | Every word of every slide |
| S6-03 open or view | 5 | Playwright, unsafe PDF |
| S6-04 new since the last visit | 7 | Visit tests |
| S6-05 own files | 7; 06b, Task 6 | Upload tests |
| S6-06 recordings (S) | 6 | Table of addresses |
| S6-07 by meaning (S) | 8 | Scripted vectors, and by hand |
| Edge: replaced file, same name | 1, 3 | Both ways |
| Edge: outside link with a login | 6 | Row text, no request |
| Edge: locked course | 3 | 403 leaves the text |
| Done when: a term from any slide finds that slide | 4 | Every word of every slide; then 10 real ones by hand |

### Validation Commands
```bash
npm run check && npm test && npm run build && npm run test:e2e && npm run audit
```
New rules in `tests/architecture.rs`: only `crates/engine/src/materials/` names `material`, `material_text`, `material_visit`, `material_vector` or `material_match` in SQL; no `dangerouslySetInnerHTML`, `iframe` or `innerHTML` in `src/web/materials`; `zip`, `quick_xml` and `pdfium_render` only in `crates/engine/src/documents`.

### Acceptance Criteria
- [ ] Every trace row has a passing test, and the commands above pass
- [ ] By hand, on the real courses: 10 terms from 10 slides are found with the right number; 5 of them opened in Canvas
- [ ] By hand: disk use after the first week is as Settings says, and at least 10 GB are free
- [ ] A course file with a script, opened in every way the app offers, runs nothing

### Risks
| Risk | Likelihood | Impact | Mitigation |
|---|---|---|---|
| Slides are pictures of text | Medium | Medium | Said by number. 02a's OCR can read them later, as a tap for one file. |
| A new kind of harmful file | Low | High | Child process with limits, counted bytes, nothing drawn but pictures of PDF pages |
| The disk fills up | Medium | High | Two limits, asked before each download, backup copies counted |
| The matching rowid or index goes wrong | Low | Medium | [Rebuild the search] in Settings makes the index again from `document_page` |

### Notes
- **For Section 8**: `search_materials` for "where did we cover entropy?", then 06b's `lectures_of` for the lecture. File text is UNTRUSTED_TEXT.
- **For Section 10**: `read_material_text` gives text by slide. Under 20 letters on most slides is `no_text`: say so instead of making questions.
- **Confidence**: 8 out of 10. Search is tried. PowerPoint reading follows the published structure, but was not run on real files. Drawing pages in a child process is not tried.

## Part 06b: Lectures and their slides
### Summary
Lectures get a number and a topic, and one pure function connects them to the files of [06a](#part-06a-the-library): confirmed, likely with up to three options, or not found. One tap answers, and no later sync undoes an answer. Later sections ask one function, `get_lecture`, for everything about a lecture. Which parts are built depends on test 0B.

### User Story
As a student, I open Tuesday's lecture and its slides, reading and recording are there, so that I can start studying at once.

### Problem -> Solution
`Ch5_final_v2.pptx` says nothing about the day it was taught -> the app names the lecture, shows why it thinks so, and asks when it isn't sure.

### Metadata
- **Complexity**: Large (about 25 small files)
- **Source PRD**: [docs/prd/06-materials-and-lectures.md](../prd/06-materials-and-lectures.md): S6-05 (attach to a lecture), S6-10 to S6-18
- **Needs first**: [06a](#part-06a-the-library), [03a](03-calendar-and-today.plan.md#part-03a-time-classes-and-the-calendar), [02b](02-course-knowledge.plan.md#part-02b-facts-corrections-and-the-calendar-link), [02c](02-course-knowledge.plan.md#part-02c-syllabus-review-hidden-deadlines-and-coverage), [04a](04-planner.plan.md#part-04a-making-the-plan)
- **Part 9 proofs**: none are assigned to Section 6

### What Section 0 decides
0B says how many of 10 lectures could be matched by hand, and `lectures.csv` which clues helped.

| Task | 7 or more | 4 to 6 | Under 4 |
|---|---|---|---|
| 1 Numbers and topics | yes | yes | yes |
| 2 Reading names | yes | yes | no |
| 3 Matching | yes | yes, with `may_confirm: false`: nothing is confirmed without a tap | no |
| 4 Saving, matching again | yes | yes | only the student's own attachments |
| 5 Questions, no slides | yes | yes, at most one open for each course | no |
| 6 Lecture page, attaching by hand | yes | yes | yes |
| 7 Reading, tasks, block links | yes | yes, confirmed ones only | reading and own attachments only |
| 8 Habits (S) | yes | no | no |
| 9 Proof | yes | yes, counting the right file among the options | reading, topic and links by hand |
| `get_lecture` | all states | all states | `slides.status` is `not_matched`, or `confirmed` once the student attached a file |

If 0B is not done yet: build 1, 6 and 7 first. They are the same in every case.

### UX Design
```
BIO 101 / Lecture 11                      Tue Oct 6, 10:00 - 11:15, Hall 3           [< 10]  [12 >]
Cell membranes          from the syllabus, moved one class on by the app   [That topic was skipped]
SLIDES      Likely
  Ch5_final_v2.pptx     chapter 5 is this lecture's reading; posted Oct 5     [Yes] [No]  [Show]
  slides new.pdf        "membranes" is on slide 1                             [Yes] [No]  [Show]
  [None of these]  [Choose another file]
READING     Chapter 5, pages 112 - 130          from the syllabus
RECORDING   Week 6 module                       zoom.us
RELATED     Problem set 5, due Fri              names "Lecture 11"
MY NOTES    [Add a file]
```
| Touchpoint | Behavior |
|---|---|
| Course page | New "Lectures" list: number, day, topic, status. [We're one lecture behind] and [Change the number] on each. |
| Needs you | "Is `Ch5_final_v2.pptx` from Tue Oct 6, Cell membranes?" one tap |
| Today, class | Opens its lecture page |
| Block, study screen, message | The lecture's slides stand first in the links |

### Mandatory Reading
[Part 06a](#part-06a-the-library): MATERIAL, LIBRARY_CONTRACT. [Part 03a](03-calendar-and-today.plan.md#part-03a-time-classes-and-the-calendar): CLASS_MEETING, CHANGE_SIGNAL. [Part 02b](02-course-knowledge.plan.md#part-02b-facts-corrections-and-the-calendar-link): TASK_VIEW, QUESTION_CONTRACT. [Part 04a](04-planner.plan.md#part-04a-making-the-plan): STUDY_BLOCK. [Part 05a](05-phone-and-briefs.plan.md#part-05a-messages), Task 5. `docs/prd/06-materials-and-lectures.md`.

### External Documentation
No new outside facts. Everything here is our own code and rules. How often professors name files in each way is known only from 0B.

### Patterns to Mirror
From the earlier plans, planned and not yet real code: REPOSITORY_PATTERN, ACTIVITY_PATTERN, SERVICE_AND_ROUTE_PATTERN, TEST_STRUCTURE (01a), QUESTION_CONTRACT (02b), CLASS_MEETING, CHANGE_SIGNAL (03a). This plan adds two, also **planned, not yet real code**.

#### MATCH_LECTURES
```rust
// crates/rules/src/materials/match_types.rs - days are plain dates in the school's zone. No clock, database or AI.
pub struct MatchInput {
    pub term: DayRange, pub course_code: Option<String>, pub is_day_first: bool, pub may_confirm: bool,
    pub lectures: Vec<Lecture>,             // from number_lectures, in order of the real day, cancelled ones left out
    pub files: Vec<MatchFile>,
    pub decisions: Vec<Decision>,           // { material_id, meeting_id, is_yes }: what the student said. Read only.
}
pub struct Lecture { pub meeting_id: Id, pub kind: MeetingKind, pub on: Date, pub week: u32,
    pub number: u32, pub stretch: u32,      // stretch: grows by 1 at each exam, cancelled or added class
    pub topics: Vec<Topic> }                // { title, chapters, is_sure }. Usually one. Each is tried alone.
pub struct MatchFile { pub material_id: Id, pub name: String, pub module_name: Option<String>, pub module_order: Option<u32>,
    pub posted_on: Option<Date>, pub first_pages: Vec<String> }                 // the text of the first 3 pages, if read
pub enum Clue { You, Date, Number, Position, Topic, Chapter, LoneNumber, NearDay, Posted, Habit }
pub enum Doubt { Date, Number, Position, Week, Topic,                           // this clue points at another lecture
    OtherTerm, NoClassThatDay, TwoMeanings, NoSuchLecture }
pub struct MatchOption { pub material_id: Id, pub clues: Vec<Clue>, pub against: Vec<Doubt>, pub pages: Option<PageRange> }
pub enum LectureStatus { Confirmed, Likely, NotFound }
pub fn match_lectures(input: &MatchInput) -> BTreeMap<Id, (LectureStatus, Vec<MatchOption>)>;   // by meeting_id
```

#### LECTURE_VIEW
```rust
// crates/engine/src/materials/lectures.rs - everything about one lecture. Sections 7, 8 and 10 use only this.
pub struct LectureView {
    pub meeting_id: Id, pub course_id: Id, pub kind: MeetingKind, pub number: Option<u32>,   // None: cancelled or exam
    pub starts_at: Timestamp, pub state: MeetingState,
    pub topic: Option<LectureTopic>,         // { title, is_sure, moved_by: App | User | None, sources }. Two topics: "A; B"
    pub slides: Slides,                      // { status: Confirmed | Likely | NotFound | NoSlides | NotMatched, files }. Likely: at most 3
    pub recordings: Vec<LectureFile>, pub notes: Vec<LectureFile>,          // recordings may be likely, notes never
    pub reading: Vec<ReadingLine>,           // { task_id: Option, title, page_count, web_url }
    pub tasks: Vec<RelatedTask>,             // { task_id, title, why }
}
pub struct LectureFile { pub material: MaterialView, pub status: LectureStatus, pub pages: Option<PageRange>,
    pub reasons: Vec<String>, pub doubts: Vec<String>, pub is_new_version: bool }                // reasons are finished words
pub fn get_lecture(db: &OwnerDb, meeting_id: &Id) -> Result<Option<LectureView>>;
pub fn list_lectures(db: &OwnerDb, course_id: Option<&Id>, days: &DayRange) -> Result<Vec<LectureView>>;
pub fn lectures_of(db: &OwnerDb, material_id: &Id) -> Result<Vec<(Id, LectureStatus)>>;          // meeting ids
```
A caller treats `likely` as a guess, always: it shows the word "maybe", and never states it as a fact. `no_slides` means the student said this course posts none. `Change` gets the area `materials`, announced when the files or the status of a lecture changed.

### Files to Change
| File | Action | Justification |
|---|---|---|
| `crates/engine/migrations/0011-lectures.sql` | CREATE | `material_match`, `material_decision`, `lecture_change`; `course.slides_mode` |
| `crates/rules/src/materials/`: `number_lectures.rs`, `place_topics.rs`, `read_name.rs`, `name_dates.rs`, `match_types.rs`, `match_lectures.rs`, `count_proof.rs`, `slide_range.rs`, `match_words.rs` | CREATE | Pure rules |
| `crates/engine/src/materials/`: `run_matching.rs`, `lectures.rs`, `lecture_changes.rs`, `match_questions.rs`, `related_tasks.rs`, `block_links.rs`; `routes.rs` | CREATE, UPDATE | Behavior |
| `crates/engine/src/core/changes.rs`, `crates/engine/src/app.rs`, `crates/engine/src/planner/blocks.rs`, `crates/engine/src/notify/kinds/block_start.rs`, `crates/rules/src/materials/download_order.rs` | UPDATE | Area `materials`; wiring; links; the [Material] button; near lectures first |
| `src/web/materials/`: `LecturePage.tsx`, `LectureList.tsx`, `LectureFiles.tsx`, `ChooseFile.tsx`; `src/web/calendar/` class links | CREATE, UPDATE | Screens |
| `tests/support/random_course.rs`, `tests/rules/materials/` | CREATE | Made-up courses with a known truth |

### NOT Building
- S6-08 (L). AI for matching: rules can be explained and tested, and never invent.
- Catch-up blocks and "missed" (7), "where did we cover..." as an answer (8), summaries, typed notes (10).
- Moving a date in the calendar when topics move. Only topics move. Deadlines and exams never do.
- Guessing from who made the file, or from its colors and layout.

### Step-by-Step Tasks

#### 06b, Task 1: Numbers and topics (S6-10, S6-16)
- **ACTION**: Write migration `0011`, `number_lectures.rs`, `place_topics.rs` (pure) and `lecture_changes.rs`.
- **IMPLEMENT**, numbers: each kind counts for itself, so Lab 2 is not Lecture 2. In order of the real start. Cancelled classes and classes replaced by an exam get no number. Extra classes do. `week` comes from 02a's `WhenContext`.
- **IMPLEMENT**, topics (`list_course_entries`, kind `topic`), for lectures only: a topic with a day goes to the class planned on that day (`occurrence_on`, so a moved class keeps its topic). Topics with only a week go to that week's classes in order if there are as many of each. Otherwise all classes of the week share them, with `is_sure: false`.
- **IMPLEMENT**, a cancelled class: its topic and all later ones move one class on, over exams. `moved_by: "app"`, `is_sure: false`. A topic pushed out at the end is listed under "No class left for". [That topic was skipped] stops the move from there.
- **IMPLEMENT**, `lecture_change` (`id`, `course_id`, `from_meeting_id`, `kind`, `value`): `topics` by +1 "We're one lecture behind", or -1 "We caught up": then two topics share that class. `number`: "This is lecture 12", counted on from there. All through `change_lectures(db, input, now)`, with `record_activity` and undo. After a `topics` change by the student, topics are sure again.
- **Worked example**, classes on Tue and Thu, Oct 8 is cancelled:

| Day | Planned | After the cancellation | After "one lecture behind" from Oct 13 |
|---|---|---|---|
| Oct 6 | Membranes | Membranes | Membranes |
| Oct 8 | Transport | cancelled | cancelled |
| Oct 13 | Enzymes | Transport (app) | Membranes, still (you) |
| Oct 15 | Respiration | Enzymes (app) | Transport (you) |

- **GOTCHA**: a class taken out by a break was never planned a topic, so nothing moves for it.
- **VALIDATE**: the example; two cancellations; undo of each; a cancelled class put back (topics return); labs; week topics with 3 topics for 2 classes; a course with no topics.

#### 06b, Task 2: Reading names (S6-11)
- **ACTION**: Build `read_name.rs` and `name_dates.rs`.
- **IMPLEMENT**: the ending, "(1)" and "copy" are cut off, then these rules run in this order. What one rule used, the next can't see.

| Order | Looks for | Gives |
|---|---|---|
| 1 | Course code, "F25", "Fall 2026" | Nothing, or a doubt "from another term" if it isn't this one |
| 2 | Full dates; month and day; two month-days as a span. The year decides: outside the term it is the same doubt. | `date` if there is a class that day. Otherwise `near_day`: the closest class within 3 days, with the doubt "no class that day". |
| 3 | "4up", "6 slides", "16x9" | Nothing |
| 4 | Ch, chapter, unit, module, topic, section, part, each with its number | Chapters are kept. The others are only taken out. |
| 5 | v2, rev 3, final, final3, draft, new, updated | Nothing |
| 6 | hw, pset, quiz, exam, midterm, lab, recitation, discussion, solutions, with a number | Labs and discussions are matched among their own classes. The rest is never offered as slides. |
| 7 | Week 6, wk6, W6 | The week |
| 8 | lecture, lec, L, class, session, day with a number, a word ("two") or Roman number; also "5-7", "5 & 6", "12a" | The number or range. See below for pairs. |
| 9 | A pair that stands alone: 10-06, 10.6, 1006 | A date, only if there is a class that day. Four digits without a sign are only `lone_number`. |
| 10 | One number at the start, at the end, or after "slides" | `lone_number` |

- **IMPLEMENT**, a pair after "Lecture": a range needs the second to be larger by at most 3 and not above the number of lectures; a date needs a class that day. Only one fits: that one. **Both fit: both are kept, with the doubt "could be a date or numbers".**
- **Checked** with a throwaway version. Term Aug 24 to Dec 18, 2026, classes Tue and Thu, 28 lectures, course code BIO 101:

| Name | Read as | Name | Read as |
|---|---|---|---|
| `Lecture_10-06.pdf` | Oct 6 | `Ch5_final_v2.pptx` | chapter 5, nothing else |
| `Lecture 10-11.pdf` | lectures 10 and 11 (Oct 11 is a Sunday) | `Chapter 10-11.pdf` | chapters 10 and 11 |
| `Lecture 9-10.pdf` | **both**: 9 and 10, or Sep 10 | `ch 10.6 notes.pdf` | chapter 10, not Oct 6 |
| `Lecture 10-05.pdf` | Oct 5, no class that day | `Ch5_10-06.pptx` | Oct 6, chapter 5 |
| `Lec12_membranes_v2.pdf` | lecture 12 | `BIO101-F25-Lecture 12.pdf` | lecture 12, from another term |
| `Lectures 5-7.pdf` | 5 to 7 | `Lecture 12 (2025-10-07).pdf` | lecture 12, from another term |
| `Lecture 12a.pdf` | 12, first part | `Week 6 - Lecture 2.pdf` | the second class of week 6 |
| `Lecture 3.2.pdf` | could be lecture 3, part 2 | `Week 6 (Oct 5-9)` | Oct 5 to 9 |
| `Lecture IV - Enzymes.pdf` | lecture 4 | `HW 4 solutions.pdf` | homework, not offered |
| `20261006.pdf`, `10.6.26 X.pdf` | Oct 6 | `Lab 5 - Osmosis.pptx` | lab 5 |
| `2026-10-06 slides.pdf` | Oct 6 (not "06 slides") | `Midterm 2 review.pdf` | exam, not offered |
| `12 - Membranes.pdf` | maybe 12 | `lecture12_4up.pdf` | lecture 12 |
| `Slides 1006.pdf` | maybe Oct 6 | `final_final3.pptx` | nothing |

In a spring term with a class on Feb 3, `Lecture_02-03.pdf` is both, and in fall it is lectures 2 and 3.
- **GOTCHA**: `is_day_first` (02a) turns 6-10 into Oct 6 for schools that write so. It is a setting, not a guess.
- **VALIDATE**: this table as a test, the names of the user's own `lectures.csv` run by the user, and 500 characters of nonsense in under 5 ms (no slow patterns).

#### 06b, Task 3: Matching (S6-11, S6-12, S6-14)
- **ACTION**: Build `count_proof.rs` and `match_lectures.rs`.
- **MIRROR**: MATCH_LECTURES
- **IMPLEMENT**, what each clue points at:

| PRD clue | Rule | Points for the order |
|---|---|---|
| 1 `you` | The student said yes. "No" takes the pair out for good. | always first |
| 2 `date` | The day in the file's name or module title is a class day. A span: all classes in it. | 5 |
| 3 `number` | The lecture with that number. A range: all of them. | 4 |
| 4 `position` | The module or name gives the week, and it holds as many files as the week has classes: first to first. "Week 6 - Lecture 2" is the second class. If the counts differ, the week gives no option, but a lecture outside it is a contradiction. | 3 |
| 5 `topic` | All words of the topic are in the name or on the first 3 pages, or 60% of them in the name. Short words, numbers and endings (-s, -ies) don't count. More than 3 lectures fit: no clue. | 2 |
| 5 `chapter` | The syllabus gives this chapter to the lecture, and to at most 4 | 2 |
| 6 `posted` | Posted at most 2 days before or after. **Void if 5 or more files of the course came that day.** | 1 |
| - | `lone_number`, `near_day` | 1 |

- **IMPLEMENT**, a contradiction: `date`, `number`, `position`, the week or `topic` points somewhere, but not at this lecture. Each takes 3 points off. A doubt from Task 2 counts as one for "confirmed", but takes no points off.
- **IMPLEMENT**, **confirmed**, only if there is no contradiction, no doubt, and `may_confirm`:
```
you said yes                                                                     -> confirmed
date   and one of: number, position, posted, topic that is sure and fits only this lecture     -> confirmed
number and the count is proven here, and one of: position, posted, such a topic  -> confirmed
       (if the file was posted on a normal day, "posted" must fit too)
everything else that points here                                                 -> likely
```
- **IMPLEMENT**, **the count is proven** for a lecture, within its stretch: some files have a number **and** a date in the name, or were confirmed by the student. All of them agree with our count. And either one of them is at or after this lecture and one at or before it, or one is before it and the posting day fits: with at least two files in the course whose class is known from a date in the name or from the student, the gap between class and posting lies within the gaps seen so far, and fits no other lecture.
- **Why so strict**: a class that was cancelled without the app knowing moves the professor's numbers **and** the planned topics by one, together. They then agree with each other and are both wrong.
- **IMPLEMENT**, options: a file is offered only at the lectures where it has the most points, except that a range is offered at all of its lectures. A confirmed file is not offered elsewhere, unless its range covers both. Order: points, then the closest posting day, then name, then id. At most 3. If a lecture has confirmed files, only they are shown, however many.
- **IMPLEMENT**, one big file (`slide_range.rs`): if a file covers several lectures by range, date span or topics, look for the first slide whose first line holds each lecture's topic. All found, in rising order: slides from there to the next. Otherwise the whole file, `pages: null`.
- **Checked by hand and with a throwaway version, course A**, clean, Tue and Thu, Sep 8 cancelled:

| Lecture | File, posted | Result |
|---|---|---|
| 1, Aug 25, Introduction | `Lecture_08-25.pdf`, Aug 24 | confirmed: date, posted |
| 2, Aug 27, Water and life | `Lecture 2 08-27.pdf`, Aug 26 | confirmed: date, number. This proves the count. |
| 3, Sep 1, Macromolecules | `Lecture 3 Macromolecules.pptx`, Aug 31 | confirmed: number, topic, posted, and always one day before |
| 4, Sep 3, Cell structure | `Lecture 4 Cell structure.pptx`, Sep 2 | confirmed: the same |
| 5, Sep 10, Cell membranes | `Lecture_09-10.pdf`, Sep 9 | confirmed: date, posted. As lectures 9 and 10 it can't be read, there are only 7. |
| 6, Sep 15, Enzymes | `Lecture 6 Enzymes.pptx`, Sep 14 | **likely**: after the cancelled class the count is not proven yet. One tap, and it is. |
| 7, Sep 17, Respiration | - | not found |

With all 28 lectures of the term, row 5 is unclear (9 and 10, or Sep 10), and only likely.
- **Course B**, messy, Mon and Wed, lab on Fri, exam on Oct 14:

| Lecture | File, posted | Result |
|---|---|---|
| 1, Sep 28, Atomic structure (ch. 4) | `Ch4_final_v2.pptx`, Sep 27 | likely: chapter, posted |
| 2, Sep 30, Periodic trends (ch. 4) | `Lecture 2.pdf`, Sep 30 | likely: number, posted. The count is not proven. |
| 3, Oct 5, Ionic bonding (ch. 5) | `Ch5_10-05.pptx`, Oct 5 | confirmed: date, posted, chapter |
| 4, Oct 7, Covalent bonding (ch. 5) | `CHEM110-F25-Lecture 4.pdf`, Oct 7 | likely: number, posted, but from another term |
| 5, Oct 12, Lewis structures | `slides new.pdf`, Oct 12, topic on slide 2 | likely: topic, posted |
| 5, second option | `Lecture 10-11.pdf`, Oct 12 | likely, last: Oct 11 is a Sunday |
| 6, Oct 19 and 7, Oct 21 | `Lectures 6-7.pdf`, Oct 22 | likely for both: number |
| Lab 2, Oct 9 | `Lab 2 - Titration.pptx`, Oct 8 | likely: number among the labs. Not offered for lecture 2. |
| - | `HW 4 solutions.pdf` | offered nowhere |

- **Tried** on 7,500 made-up courses (three seeds, about 230,000 lectures with files): nine ways to name files, forgotten cancellations, exams that the professor counts or not, "Lecture 0", everything posted on one day, reused names, late files. A looser version, where number plus topic was enough without a proven count, marked 316 of about 93,000 wrongly as confirmed. **With the rules above: none.** 15% are confirmed without any tap. After five taps for each course it is 34%, and for another 41% the right file is among the options. Files with dates do best (70% after five taps). Real courses may differ in both directions.
- **GOTCHA**: these courses are made by us. That none was wrong there is no proof for real ones. The acceptance check is the user's own courses.
- **VALIDATE**: each row of both courses; each clue alone; each contradiction; `may_confirm: false`; and `random_course.rs` as a test: 300 courses with a printed seed, **no wrong confirmed one**, the same input gives the same answer, and the order of files changes nothing.

#### 06b, Task 4: Saving, and matching again (S6-15)
- **ACTION**: Build `run_matching.rs`.
- **MIRROR**: REPOSITORY_PATTERN, ACTIVITY_PATTERN
- **IMPLEMENT**, two tables with one writer each, as in 03a. `material_match` (`meeting_id`, `material_id`, `status`, `clues`, `pages`) is written only by the app, and replaced on each run. `material_decision` (`meeting_id`, `material_id`, `is_yes`, `made_at`, `content_at`) is written only when the student taps. **`run_matching.rs` can't undo an answer, since it never writes the second table.** `architecture.rs` checks that.
- **IMPLEMENT**, runs: after an import that changed files, after a file's text was read, on `meetings` and `course`, after an answer or a change of Task 1. It writes only differences, then announces `materials` for the course.
- **IMPLEMENT**, what can happen to a confirmed file:

| Event | Result |
|---|---|
| New version, same record or same name | The answer stays. "New version since Oct 7" until it is opened. |
| Gone from Canvas | Stays, with "No longer in Canvas" and our text |
| The class is cancelled afterwards | Stays with that class, and one question, `slides_move:<meeting_id>`: "Do these slides move to Oct 13?" [Yes] [No]. Yes is a no for the old class and a yes for the new one. |
| The class is moved | Nothing. The id is the same. |
| Confirmed by the app, and now a contradiction appears | Back to likely, with an entry in Activity. Only the student's own answer is final. |

- **IMPLEMENT**, posted late: a new file is matched on the import that brings it. Activity: "`Lecture 11.pdf` was attached to Tue Oct 6". Section 7 may tell the phone.
- **IMPLEMENT**, `download_order.rs` gets the files that a lecture of the last 7 or next 3 days could need, first. The name is enough for a first match, the text comes after.
- **GOTCHA**: matching runs in the same transaction as the import, and takes milliseconds. Reading files doesn't, so it is its own job.
- **VALIDATE**: all rows; answer yes, then 50 random imports: the answer is still there; answer no: never offered again; undo of an answer; two runs without a change write nothing; a restore keeps the answers.

#### 06b, Task 5: Questions (S6-13, and courses without slides)
- **ACTION**: Build `match_questions.rs`.
- **MIRROR**: QUESTION_CONTRACT
- **IMPLEMENT**, `likely_match:<meeting_id>`: options are the files with their reason, and "None of these". Asked only for lectures of the last 7 days and the next 2, and at most 2 open for each course. Those come first whose answer proves the count. It expires 14 days after the lecture. On the lecture page every likely one can be answered at any time.
- **IMPLEMENT**, "None of these" is a no for each option shown. A new file later may ask again, with new evidence.
- **IMPLEMENT**, `lecture_count:<course_id>`: two answers in one stretch show the same difference: "The professor's numbers are one higher than ours. Count that way from Oct 6?" [Yes] [No]. Yes is a `number` change (Task 1).
- **IMPLEMENT**, `no_slides:<course_id>`: 6 lectures were held over at least 3 weeks, and no `slides` file exists: "Bio seems to post no slides. Stop looking?" [Stop looking] [They come late]. Stop sets `course.slides_mode = 'none'`: status `no_slides`, no questions, no "not found". Any other answer: not again for 4 weeks. If a slides file arrives later, the mode goes back by itself, with an entry in Activity.
- **GOTCHA**: matching reads only what each sync brings anyway, so "stop looking" saves the student's attention, not requests.
- **VALIDATE**: answers and undo; a lecture 8 days ago asks nothing; 5 likely ones give 2 questions; no slides, then a first file; a file that a new sync removes withdraws its question.

#### 06b, Task 6: The lecture page (S6-05, S6-13, S6-14)
- **ACTION**: Build `lectures.rs`, the routes and the four screens.
- **MIRROR**: LECTURE_VIEW
- **IMPLEMENT**: `get_lecture` joins `list_meetings`, the numbers, topics, matches and decisions, `list_materials` and Task 7. `match_words.rs` turns clues into words: "Dated Oct 6", "Lecture 11", "Second file of Week 6", "Says 'cell membranes' on slide 1", "Posted Oct 5". Doubts too: "The name says fall 2025".
- **IMPLEMENT**, [Yes], [No], [Choose another file] (search of 06a within the course), [Add a file] (own notes, kind `own`, attached at once), [Remove]. A file may be attached to several lectures. All with undo.
- **IMPLEMENT**, recordings use the same matching: date, number, position. A link inside an item of the lecture's module is `position` only.
- **IMPLEMENT**: without topics or slides the page still shows the day, reading, tasks and own files, never an empty box.
- **VALIDATE**: one page for each status; a file for three lectures; a cancelled class; lab page; phone width; keyboard and axe as in 03b, Task 7.

#### 06b, Task 7: Reading, related tasks and block links (S6-18, S)
- **ACTION**: Build `related_tasks.rs` and `block_links.rs`, and use them in `blocks.rs` and `block_start.rs`.
- **IMPLEMENT**, reading: the `reading` task 02c made from this topic: the course's tasks of type `reading` due on the topic's planned day. None found: the topic's own `reading` text, with `task_id: null`. If the topic moved, the reading moves with it on this page. Its deadline doesn't, since a deadline is a fact (02b).
- **IMPLEMENT**, a task is related, with its reason in words, if its title, description or `covers` names the lecture ("Lecture 11", "Lectures 9 to 16"), or holds all words of a topic with at least two words, or it stands in the same module as a confirmed file of this lecture and in no other lecture's.
- **IMPLEMENT**, `links_for_block(db, block)`, put before the task's own links in `StudyBlockView.links`:

| Block's work | Lectures |
|---|---|
| Reading task | The lecture of its topic |
| Assignment, quiz | Related ones, the latest first, at most 3 |
| Exam study | None here. From [10b](10-study-mode.plan.md#part-10b-exam-plans), Task 5: the slides of the block's topics. |
| `catchup:<meeting_id>` (Section 7) | That one |

Labels: "Slides, lecture 11", or "Maybe: Ch5_final_v2.pptx" if likely. A slide range is in the label: "slides 14 to 31".
- **IMPLEMENT**, the address: `web_url` first, since it works with the PC off. Files with only an `app_path` come after all `https` links and say "on your PC". [Material] in the message uses the first `https` link, and is left out if there is none.
- **GOTCHA**: links are worked out when a block is read, not stored. A late file appears without a new plan. The planner's answer to `materials` finds the same hash and changes nothing (04b).
- **VALIDATE**: each row; confirmed before likely; an own file never on [Material]; a likely link never without "Maybe"; "Lectures 9 to 16" gives the 3 latest.

#### 06b, Task 8: The professor's habits (S6-17, S)
- **ACTION**: Add to `count_proof.rs` and `match_lectures.rs`. Nothing is stored: habits are worked out from the answers on each run.
- **IMPLEMENT**, at least 2 confirmed by the student, and none against it:

| Habit | Then |
|---|---|
| Files named with a date were all right | A date alone confirms. The clue is `habit`. |
| `12 - Membranes` or `Slides12` was lecture 12 | A lone number in the same place counts as `number` |
| Usual gap between class and posting | Part of the proof of the count (Task 3) |

- **IMPLEMENT**: one answer against a habit ends it, and what rested on it goes back to likely.
- **VALIDATE**: 2 yes; 2 yes and 1 no; undo of one; the random courses with 3, 5 and 10 answers, no wrong confirmed one.

#### 06b, Task 9: The section's proof
- **ACTION**: The user goes through the lectures of all real courses once: right, wrong or missing, on a page made for it (development only, like 02c's). The app counts. No agent sees the real course data.
- **IMPLEMENT**: three numbers for each course: confirmed and right, right file among the options, wrong confirmed. The first two together must reach 7 in 10, and the third must be 0. **One wrong confirmed match blocks the section**: its names go, made anonymous by the user, into the table of Task 2, and the rule is fixed.
- **VALIDATE**: results in `docs/results/06-results.md`, courses only as Course A, B.

### Trace table
| Requirement | Task | Test |
|---|---|---|
| S6-05 own files to a lecture | 6 | Attach, undo |
| S6-10 numbers, topics | 1 | Worked example |
| S6-11 clues | 2, 3 | Table of names, each clue |
| S6-12 one status | 3 | Courses A and B |
| S6-13 options, reasons, remember | 5, 6 | Question tests, 50 imports |
| S6-14 many to many | 3, 6 | Ranges, one file for three lectures |
| S6-15 match again, keep answers | 4 | Two tables, one writer each |
| S6-16 cancelled, one behind | 1 | Worked example, undo |
| S6-17 habits (S) | 8 | Random courses with answers |
| S6-18 reading, tasks, topic (S) | 7 | Related table |
| Edge: all posted on day one | 3 | `posted` is void |
| Edge: one huge file | 3 | `slide_range.rs` |
| Edge: replaced file | 4; 06a, Task 1 | Answer stays |
| Edge: labs | 1, 3 | Course B |
| Edge: no slides | 5 | `no_slides` |
| Done when: 7 in 10, or the reduced version | 9 | By hand |
| Done when: nothing confirmed is wrong | 3, 9 | Random courses; by hand |
| Done when: a late file attaches itself | 4 | Fake Canvas, second sync |

### Validation Commands
```bash
npm run check && npm test && npm run build && npm run test:e2e
```
New rules in `tests/architecture.rs`: only `crates/engine/src/materials/` names `material_match`, `material_decision` or `lecture_change` in SQL; `run_matching.rs` never writes `material_decision`.

### Acceptance Criteria
- [ ] Every trace row that the 0B result keeps has a passing test, and the commands pass
- [ ] Task 9: 7 in 10, and no wrong confirmed one
- [ ] By hand: a file posted after class stands on its lecture after the next sync, and first in its block's links

### Risks
| Risk | Likelihood | Impact | Mitigation |
|---|---|---|---|
| A wrong file is shown as confirmed | Low | High | Proof of the count, no doubt allowed, Task 9 |
| Too many taps | Medium | Medium | At most 2 questions for each course, and those first that settle others |
| The syllabus has no topics by day | High | Medium | Dates and numbers work without topics |
| Topics move wrongly after a cancelled class | Medium | Low | Marked, not sure, one tap to stop |

### Notes
- **For Section 7**: `get_lecture(db, meeting_id)` holds what S7-10 needs. `slides.status` `not_found` means "not posted yet" (S7-13), `no_slides` and `not_matched` mean "plan with topic and reading, don't wait". Listen to `materials` for late slides, and compare before telling: once for each lecture.
- **For Section 8**: `search_materials`, then `lectures_of`. For a likely one say "maybe Oct 6". "We're one lecture behind" is `lecture_change`.
- **For Section 10**: `read_material_text(db, id, pages)` for a lecture's slides; likely files only after the student confirmed them. Typed notes get their own table with `meeting_id`.
- **Confidence**: 7 out of 10. The rules were tried on made-up courses only. Real names decide, which is what 0B and Task 9 are for.
