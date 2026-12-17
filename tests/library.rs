use asterism::{Block, Collection, Coverage, Kind, Library, Paper, Query, Work};
use std::fs;

fn collection(text: &str) -> Collection {
    Collection {
        name: "Field notes".into(),
        zh: String::new(),
        examples: vec![],
        papers: vec![Paper {
            work: Work {
                id: "work-1".into(),
                title: "An example".into(),
                text_source: Coverage::Typeset,
                url: "https://example.org/work".into(),
                ..Work::default()
            },
            blocks: vec![
                Block {
                    text: "lemma_one_reduction".into(),
                    kind: Kind::Contents,
                    ..Block::default()
                },
                Block {
                    text: text.into(),
                    anchor: Some("proof".into()),
                    ..Block::default()
                },
                Block {
                    text: "lemma_one".into(),
                    kind: Kind::Reference,
                    ..Block::default()
                },
            ],
        }],
    }
}

#[test]
fn citation_survives_replacement_and_rejects_corruption() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;
    let dir = temp.path();
    let first = Library::publish(dir, collection("Theorem lemma_one_reduction 原文"), None)?;
    let q = Query {
        q: "lemma_one_reduction".into(),
        ..Default::default()
    };
    let result = first.search(&q)?;
    assert_eq!(result.total, 1);
    let hit = &result.items[0];
    assert_eq!(hit.hits.len(), 2);
    let id = &hit.hits[0];
    let literal = hit.preview.as_ref().unwrap().literal.as_ref().unwrap();
    let block = first.resolve(id)?.unwrap().block;
    assert_eq!(
        &block.text[literal.start_byte..literal.end_byte],
        "lemma_one_reduction"
    );
    assert_eq!(
        hit.preview.as_ref().unwrap().url,
        "https://example.org/work#proof"
    );
    let second = Library::publish(dir, collection("A revised theorem"), None)?;
    assert_eq!(second.search(&q)?.items[0].hits.len(), 1);
    let old = second.resolve(id)?.unwrap();
    assert!(!old.current);
    assert_eq!(old.block.text, "Theorem lemma_one_reduction 原文");
    assert!(first.resolve(id)?.unwrap().current);
    fs::write(dir.join("snapshots").join(hit.revision), "{}")?;
    assert!(second.resolve(id).is_err());
    Ok(())
}

#[test]
fn failed_import_preserves_catalogue_and_identifier_boundaries() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;
    let dir = temp.path();
    let mut data = collection("Lemma lemma_one_reduction gives a reduction");
    Library::publish(dir, data.clone(), None)?;
    data.papers.push(data.papers[0].clone());
    assert!(Library::publish(dir, data, None).is_err());
    let library = Library::open(dir, None)?;
    let q = Query {
        q: "lemma_one".into(),
        ..Default::default()
    };
    let result = library.search(&q)?;
    assert_eq!(result.items[0].hits.len(), 1);
    assert_eq!(
        result.items[0].preview.as_ref().unwrap().kind,
        Kind::Reference
    );
    assert_eq!(
        library
            .search(&Query {
                q: "\"missing theorem\"".into(),
                ..Default::default()
            })?
            .total,
        0
    );
    Ok(())
}
