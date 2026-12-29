//! P20, P27 · pictures and charts reach the HTML and the PDF when what they are goes out.

use vivarium_core::{
    Document, GoesOut, OutputBlock, PictureData, PictureKind, Pictures, html_output_with,
    pdf_output_with,
};

const SOURCE: &str = "---\ntype: Branch\n---\n\nUno.\n\n![La lonja](part.assets/lonja.png)\n\n```grafica\ntipo: barras\ntitulo: Redes\ndatos:\n  Nora: 3\n  Theo: 1,5\n```\n\n```grafica\ntipo: anillo\ndatos:\n  Iris: 2\n```\n\n```grafica\ntipo: cifra\nvalor: 17 %\ntexto: de la marea\n```\n\n```grafica\ntipo: barras\ndatos:\n  Nora: muchas\n```\n";

fn blocks(release: GoesOut) -> Vec<OutputBlock> {
    Document::parse(SOURCE.to_owned()).output_blocks_of(release)
}

fn pictures() -> Pictures {
    Pictures::from([(
        "part.assets/lonja.png".to_owned(),
        PictureData {
            kind: PictureKind::Jpeg,
            data: vec![1, 2, 3],
            jpeg: vec![0xff, 0xd8, 0xff, 0xd9],
            width: 40,
            height: 20,
        },
    )])
}

#[test]
fn e156_the_html_and_the_pdf_hold_the_picture_and_draw_the_charts() {
    let blocks = blocks(GoesOut::All);
    let html = html_output_with(&blocks, &pictures());
    assert!(
        html.contains("src=\"data:image/jpeg;base64,AQID\" alt=\"La lonja\""),
        "{html}"
    );
    assert_eq!(html.matches("<svg").count(), 3, "{html}");
    assert!(html.contains(">Redes</text>") && html.contains(">17 %</text>"));
    // A chart that cannot be drawn is shown as its words.
    assert!(html.contains("Nora: muchas</code>"), "{html}");
    let pdf = pdf_output_with(&blocks, &pictures());
    let said = String::from_utf8_lossy(&pdf);
    assert!(said.contains("/Subtype /Image /Width 40 /Height 20") && said.contains("/Im0 Do"));
    assert!(said.contains("(Redes) Tj") && said.contains(" rg "));
}

#[test]
fn e155_a_text_only_species_keeps_pictures_and_charts_unless_marked() {
    assert!(
        blocks(GoesOut::Text)
            .iter()
            .all(|block| !matches!(block, OutputBlock::Picture { .. } | OutputBlock::Chart(_)))
    );
}

#[test]
fn e156_a_description_cannot_break_out_of_its_attribute() {
    let blocks = vec![OutputBlock::Picture {
        path: "part.assets/lonja.png".to_owned(),
        alt: "La \" onload=\"alert(1) <b>".to_owned(),
    }];
    let html = html_output_with(&blocks, &pictures());
    assert!(
        html.contains("alt=\"La &quot; onload=&quot;alert(1) &lt;b&gt;\" style="),
        "{html}"
    );
}

/// A picture or a chart followed by a comment is a paragraph until the comment goes.
const COMMENTED: &str = "---\ntype: Branch\n---\n\nUno.\n\n![La lonja](part.assets/lonja.png)\n<!-- mejor otra -->\n\n![Redes](part.assets/redes.png) <!-- nota -->\n\n```grafica\ntipo: cifra\nvalor: 3\n```\n<!-- revisar -->\n\nDos.\n";

#[test]
fn e155_a_comment_after_a_picture_does_not_let_it_out() {
    let document = Document::parse(COMMENTED.to_owned());
    let blocks = document.output_blocks_of(GoesOut::Text);
    assert_eq!(blocks.len(), 2, "{blocks:?}");
    let copy = document.publishing_copy_of(GoesOut::Text);
    for text in [&copy.plain, &copy.html] {
        assert!(!text.contains("lonja") && !text.contains("Redes"), "{text}");
        assert!(!text.contains("cifra") && text.contains("Dos."), "{text}");
    }
    assert!(!copy.plain.contains("\n\n\n"), "{:?}", copy.plain);
    // What the files of a work send out keeps them, and the copy still cannot hold them.
    let all = document.output_blocks_of(GoesOut::All);
    assert!(
        all.iter()
            .any(|block| matches!(block, OutputBlock::Picture { .. }))
    );
    assert!(
        !document
            .publishing_copy_of(GoesOut::All)
            .plain
            .contains("lonja")
    );
}

#[test]
fn e155_a_picture_marked_to_go_out_goes_with_its_comment_taken_out() {
    let source = "---\ntype: Branch\n---\n\n<!-- vivarium: goes-out -->\n![La lonja](part.assets/lonja.png) <!-- nota -->\n";
    let blocks = Document::parse(source.to_owned()).output_blocks_of(GoesOut::Text);
    assert!(
        matches!(blocks.as_slice(), [OutputBlock::Picture { alt, .. }] if alt == "La lonja"),
        "{blocks:?}"
    );
}

#[test]
fn e156_the_copy_says_when_the_files_hold_what_it_leaves_out() {
    let document = Document::parse(SOURCE.to_owned());
    assert!(document.publishing_copy_of(GoesOut::All).in_files);
    // A novel's files do not hold them either.
    assert!(!document.publishing_copy_of(GoesOut::Text).in_files);
}
