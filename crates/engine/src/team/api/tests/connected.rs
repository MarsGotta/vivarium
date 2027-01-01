//! Who is connected is asked of both assistants at once, and kept until something says it may have changed.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;

use crate::base::assistants::{Connected, Model};
use crate::store::Directory;
use crate::team::api::tests::tool_server::{Run, Test, WORK, opened};
use crate::team::assistants::OneTurn;

const BOTH: Connected = Connected {
    claude: true,
    codex: true,
};

/// A `claude` whose turns all fail. Told `together`, it says its version only once `codex` has been asked too,
/// for which it waits five seconds.
const CLAUDE: &str = r#"#!/bin/sh
here="${0%/*}"
if [ "$1" = -p ]; then /bin/cat > /dev/null; exit 1; fi
echo "claude $*" >> "$here/asked"
if [ "$1" = --version ]; then
  for turn in $(/usr/bin/seq 100); do
    if [ ! -f "$here/together" ] || /usr/bin/grep -q '^codex' "$here/asked"; then
      echo '9.9.9 (Claude Code)'; exit 0
    fi
    /bin/sleep 0.05
  done
  exit 1
fi
if [ "$2" = logout ]; then : > "$here/out"; exit 0; fi
if [ -f "$here/out" ]; then echo '{"loggedIn":false}'; exit 1; fi
echo '{"loggedIn":true,"authMethod":"claude.ai","email":"nora@example.com"}'
"#;

const CODEX: &str = r#"#!/bin/sh
echo "codex $3 $4" >> "${0%/*}/asked"
echo 'Logged in using ChatGPT' >&2
"#;

/// The folder of the two programs, where each writes down what it was asked.
struct Tools(tempfile::TempDir);

impl Tools {
    fn new(run: &Run) -> Result<Self, Box<dyn std::error::Error>> {
        let folder = tempfile::tempdir()?;
        for (name, script) in [("claude", CLAUDE), ("codex", CODEX)] {
            let program = folder.path().join(name);
            fs::write(&program, script)?;
            fs::set_permissions(&program, fs::Permissions::from_mode(0o755))?;
        }
        run.engine.programs.claude_found_in(folder.path());
        run.engine.programs.codex_found_in(folder.path());
        Ok(Self(folder))
    }

    fn log(&self) -> PathBuf {
        self.0.path().join("asked")
    }

    /// What was started to ask who is connected since the last look, in the order of the alphabet.
    fn asked(&self) -> Vec<String> {
        let said = fs::read_to_string(self.log()).unwrap_or_default();
        let _ = fs::remove_file(self.log());
        let mut lines: Vec<String> = said.lines().map(str::to_owned).collect();
        lines.sort();
        lines
    }
}

const THREE: [&str; 3] = [
    "claude --version",
    "claude auth status",
    "codex login status",
];

#[test]
fn both_are_asked_at_once_and_only_the_first_time() -> Test {
    let run = opened()?;
    let tools = Tools::new(&run)?;
    fs::write(tools.0.path().join("together"), "")?;
    let runtime = tokio::runtime::Runtime::new()?;
    assert_eq!(runtime.block_on(run.engine.connected_assistants()), BOTH);
    assert_eq!(tools.asked(), THREE);
    assert_eq!(runtime.block_on(run.engine.connected_assistants()), BOTH);
    assert!(runtime.block_on(run.engine.codex_connected()));
    assert_eq!(tools.asked(), Vec::<String>::new());
    Ok(())
}

#[test]
fn where_only_codex_matters_claude_is_left_alone() -> Test {
    let run = opened()?;
    let tools = Tools::new(&run)?;
    let runtime = tokio::runtime::Runtime::new()?;
    assert!(runtime.block_on(run.engine.codex_connected()));
    assert_eq!(tools.asked(), ["codex login status"]);
    Ok(())
}

#[test]
fn only_a_request_that_names_codex_asks_who_is_connected() -> Test {
    let run = opened()?;
    let tools = Tools::new(&run)?;
    let runtime = tokio::runtime::Runtime::new()?;
    assert!(runtime.block_on(run.engine.named_can_answer(None)));
    assert!(runtime.block_on(run.engine.named_can_answer(Some(Model::Claude))));
    assert_eq!(tools.asked(), Vec::<String>::new());
    assert!(runtime.block_on(run.engine.named_can_answer(Some(Model::Codex))));
    assert_eq!(tools.asked(), ["codex login status"]);
    Ok(())
}

#[test]
fn a_sign_out_is_known_without_asking_again() -> Test {
    let run = opened()?;
    let tools = Tools::new(&run)?;
    let runtime = tokio::runtime::Runtime::new()?;
    assert_eq!(runtime.block_on(run.engine.connected_assistants()), BOTH);
    tools.asked();
    runtime.block_on(run.engine.claude_auth(false));
    assert_eq!(tools.asked(), ["claude auth logout", "claude auth status"]);
    let after = Connected {
        claude: false,
        codex: true,
    };
    assert_eq!(runtime.block_on(run.engine.connected_assistants()), after);
    assert_eq!(tools.asked(), Vec::<String>::new());
    Ok(())
}

#[test]
fn after_a_turn_that_fails_they_are_asked_again() -> Test {
    let run = opened()?;
    let tools = Tools::new(&run)?;
    let runtime = tokio::runtime::Runtime::new()?;
    assert_eq!(runtime.block_on(run.engine.connected_assistants()), BOTH);
    tools.asked();
    let work = Directory::open(&run.space.path().join(WORK))?;
    let assistant = run.engine.assistant_for(Model::Claude, &work);
    let turn = run
        .engine
        .programs
        .one_turn::<serde_json::Value>(assistant, ("Nora".to_owned(), OneTurn::TreeReply));
    assert!(runtime.block_on(turn).is_err());
    tools.asked();
    assert_eq!(runtime.block_on(run.engine.connected_assistants()), BOTH);
    assert_eq!(tools.asked(), THREE);
    Ok(())
}
