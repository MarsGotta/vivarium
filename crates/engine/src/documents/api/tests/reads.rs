//! What a view of the documents reads: each file of the work once at most.

use std::fs;

use crate::base::reads;
use crate::team::api::tests::tool_server::{Test, WORK, opened};

#[test]
fn the_outline_of_a_work_reads_each_file_once() -> Test {
    let run = opened()?;
    let work = fs::canonicalize(run.space.path())?.join(WORK);

    let (outline, read) = reads::under(&work, || run.engine.outline_structure(WORK));

    outline?;
    let again: Vec<_> = read.iter().filter(|(_, times)| *times > 1).collect();
    assert!(again.is_empty(), "{again:?}");
    Ok(())
}
