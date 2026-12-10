//! A branch's comments, as the review keeps them: one file per branch under the work's
//! `.vivarium/leaves/`, named after the branch's own path inside the work with `.json` at its end
//! (`branches/ep3-harvest-festival/ch-05-iris/part-2.md.json`).
//!
//! This change only counts the comments that are still open, to tell the author the truth before
//! marking a part as published. A file that is not there, or that cannot be read, holds no
//! comments: nothing is invented for it.

use std::fs;
use std::path::Path;

use serde::Deserialize;

/// The comments of one branch, as they are kept on disk.
#[derive(Deserialize)]
struct Leaves {
    #[serde(default)]
    comments: Vec<Comment>,
}

/// One comment. Only its status is read here.
#[derive(Deserialize)]
struct Comment {
    #[serde(default)]
    status: String,
}

/// How many comments of the branch whose file is `branch_file` are open.
pub(crate) fn open_comments(work: &Path, branch_file: &Path) -> u32 {
    let Ok(relative) = branch_file.strip_prefix(work) else {
        return 0;
    };
    let file = work
        .join(".vivarium")
        .join("leaves")
        .join(format!("{}.json", relative.display()));
    let Ok(source) = fs::read_to_string(file) else {
        return 0;
    };
    let Ok(leaves) = serde_json::from_str::<Leaves>(&source) else {
        return 0;
    };
    let open = leaves
        .comments
        .iter()
        .filter(|comment| comment.status == "open")
        .count();
    u32::try_from(open).unwrap_or(u32::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn leaves(work: &Path, body: &str) {
        let dir = work.join(".vivarium/leaves/branches/ep3/ch-05");
        assert!(fs::create_dir_all(&dir).is_ok(), "the leaves folder");
        assert!(
            fs::write(dir.join("part-2.md.json"), body).is_ok(),
            "the leaves file"
        );
    }

    #[test]
    fn counts_the_comments_that_are_open() {
        let work = std::env::temp_dir().join("vivarium-comments-test");
        let _ = fs::remove_dir_all(&work);
        leaves(
            &work,
            r#"{"comments":[{"id":"c1","status":"open"},{"id":"c2","status":"open"},{"id":"c3","status":"resolved"}]}"#,
        );
        let branch = work.join("branches/ep3/ch-05/part-2.md");
        assert_eq!(open_comments(&work, &branch), 2);
        let _ = fs::remove_dir_all(&work);
    }

    #[test]
    fn a_branch_without_comments_holds_none() {
        let work = std::env::temp_dir().join("vivarium-comments-none");
        let _ = fs::remove_dir_all(&work);
        let branch = work.join("branches/ep3/ch-05/part-2.md");
        assert_eq!(open_comments(&work, &branch), 0);
    }
}
