//! E156 · the files of a whole work: title and author, an index and the texts in order.

use vivarium_core::{Book, BookPart, Document, html_book, pdf_book};

fn book() -> Book {
    let text = Document::parse("Nora abre la lonja.\n".to_owned());
    Book {
        front: Some(("Mareas & redes".to_owned(), Some("Iris".to_owned()))),
        index: Some("Índice".to_owned()),
        parts: vec![
            BookPart {
                depth: 0,
                title: "Puerto".to_owned(),
                blocks: Vec::new(),
            },
            BookPart {
                depth: 1,
                title: "La lonja".to_owned(),
                blocks: text.output_blocks(),
            },
        ],
    }
}

#[test]
fn e156_the_html_has_title_author_an_index_that_links_and_the_texts() {
    let html = html_book(&book(), &Default::default());
    assert!(html.contains("<h1>Mareas &amp; redes</h1>\n<p>Iris</p>"));
    assert!(html.contains("<a href=\"#t1\">La lonja</a>"));
    assert!(html.contains("<h3 id=\"t1\">La lonja</h3>\n<p>Nora abre la lonja.</p>"));
}

#[test]
fn e156_the_pdf_index_says_the_page_of_each_entry() {
    let pdf = String::from_utf8_lossy(&pdf_book(&book(), &Default::default())).into_owned();
    assert!(
        pdf.contains("/Count 2"),
        "the index takes one page and the texts another"
    );
    for words in ["(Mareas)", "(Iris)", "(lonja)", "(2)"] {
        assert!(pdf.contains(words), "{words}");
    }
    let bare = Book {
        front: None,
        index: None,
        ..book()
    };
    assert!(String::from_utf8_lossy(&pdf_book(&bare, &Default::default())).contains("/Count 1"));
}
