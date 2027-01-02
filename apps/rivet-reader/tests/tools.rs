//! Rivet Reader's tools through the built program, in a throwaway home: listed and called as a
//! controller does (`rivet_tools::client`). Reading a PDF's text needs PDFium, so that part
//! runs where PDFium is.

use rivet_tools::check::{Home, text};
use serde_json::json;

const READER: &str = env!("CARGO_BIN_EXE_rivet-reader");

/// A picture two pixels square, in the plainest format there is.
fn bmp() -> Vec<u8> {
    let mut out = b"BM".to_vec();
    out.extend(70u32.to_le_bytes());
    out.extend([0; 4]);
    out.extend(54u32.to_le_bytes());
    out.extend(40u32.to_le_bytes());
    out.extend(2u32.to_le_bytes());
    out.extend(2u32.to_le_bytes());
    out.extend(1u16.to_le_bytes());
    out.extend(24u16.to_le_bytes());
    out.extend([0; 24]);
    out.extend([0u8; 16]);
    out
}

/// A PDF of two pages with a line of text on each, a title and an outline entry for page 2. No
/// cross-reference table: PDFium finds the objects itself.
const PDF: &str = "%PDF-1.4
1 0 obj << /Type /Catalog /Pages 2 0 R /Outlines 9 0 R >> endobj
2 0 obj << /Type /Pages /Count 2 /Kids [3 0 R 6 0 R] >> endobj
3 0 obj << /Type /Page /Parent 2 0 R /MediaBox [0 0 300 200] /Resources << /Font << /F1 5 0 R >> >> /Contents 4 0 R >> endobj
4 0 obj << /Length 52 >> stream
BT /F1 18 Tf 20 100 Td (The lease starts in May) Tj ET
endstream endobj
5 0 obj << /Type /Font /Subtype /Type1 /BaseFont /Helvetica >> endobj
6 0 obj << /Type /Page /Parent 2 0 R /MediaBox [0 0 300 200] /Resources << /Font << /F1 5 0 R >> >> /Contents 7 0 R >> endobj
7 0 obj << /Length 53 >> stream
BT /F1 18 Tf 20 100 Td (Rent is due on the first) Tj ET
endstream endobj
8 0 obj << /Title (Lease) /Author (Sam) >> endobj
9 0 obj << /Type /Outlines /First 10 0 R /Last 10 0 R /Count 1 >> endobj
10 0 obj << /Title (Rent) /Parent 9 0 R /Dest [6 0 R /Fit] >> endobj
trailer << /Root 1 0 R /Info 8 0 R >>
%%EOF
";

#[test]
fn a_controller_lists_and_calls_the_tools() {
    let home = Home::new("reader");
    assert_eq!(home.list("reader", READER), ["reader_read_document", "reader_read_pages", "reader_search_document", "reader_list_recent", "reader_open_document"]);
    assert_eq!(text(&home.call("reader", READER, "list_recent", json!({}), false)), "No documents have been opened in Rivet Reader yet.");
    // A picture is a document of one page, with no text to read.
    let cat = home.file("Pictures/cat.bmp", bmp());
    let about = home.call("reader", READER, "read_document", json!({ "path": cat }), false);
    assert_eq!((about["structuredContent"]["kind"].as_str(), about["structuredContent"]["pages"].as_u64()), (Some("picture"), Some(1)), "{about}");
    let no = home.call("reader", READER, "read_pages", json!({ "path": cat }), false);
    assert!(no["isError"] == true && text(&no).contains("is a picture, with no text to read"), "{no}");
    // What was opened lately is the window's own list.
    let lease = home.file("Documents/lease.pdf", PDF);
    home.file(".local/state/rivet-reader/places", format!("{}\t{}\t0\t1\twidth\tcontinuous\t0\tpages\t50\n{}\t70\t0\t0\twidth\tcontinuous\t0\tpages\t90\n/gone.pdf\t1\t0\t0\twidth\tcontinuous\t0\tpages\t99\n", lease.display(), PDF.len(), cat.display()));
    let recent = home.call("reader", READER, "list_recent", json!({}), false);
    assert_eq!(recent["structuredContent"]["documents"], json!([{ "path": cat, "left_at_page": 1, "opened": 90 }, { "path": lease, "left_at_page": 2, "opened": 50 }]));
    // Opening a window is a change: a controller that can't ask is refused.
    assert_eq!(home.call("reader", READER, "open_document", json!({ "path": lease }), false)["isError"], true);
}

#[test]
fn reads_and_searches_a_pdf_where_pdfium_is() {
    if rivet_doc::pdfium_status() == rivet_doc::PdfiumStatus::Missing {
        return;
    }
    let home = Home::new("reader-pdf");
    let lease = home.file("Documents/lease.pdf", PDF);
    let about = home.call("reader", READER, "read_document", json!({ "path": lease }), false);
    assert_eq!((about["structuredContent"]["pages"].as_u64(), about["structuredContent"]["title"].as_str(), about["structuredContent"]["author"].as_str()), (Some(2), Some("Lease"), Some("Sam")), "{about}");
    assert_eq!(about["structuredContent"]["outline"][0]["title"], "Rent");
    assert_eq!(about["structuredContent"]["outline"][0]["page"], 2);
    let pages = home.call("reader", READER, "read_pages", json!({ "path": lease, "first": 1, "last": 2 }), false);
    assert_eq!(pages["structuredContent"]["read"][0]["text"].as_str().map(str::trim), Some("The lease starts in May"), "{pages}");
    assert!(text(&pages).contains("--- Page 2 ---\nRent is due on the first"));
    let found = home.call("reader", READER, "search_document", json!({ "path": lease, "words": "rent is DUE" }), false);
    assert_eq!(found["structuredContent"]["found"], json!([{ "page": 2, "around": "Rent is due on the first" }]));
    assert_eq!(home.call("reader", READER, "search_document", json!({ "path": lease, "words": "deposit" }), false)["structuredContent"]["total"], 0);
    assert_eq!(home.call("reader", READER, "read_pages", json!({ "path": lease, "first": 3 }), false)["isError"], true);
}
