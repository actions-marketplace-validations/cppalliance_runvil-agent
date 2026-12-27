//! Exercise the same rendered Markdown seen by the CLI, tools and resources.

use std::fs;
use std::sync::Arc;

use runvil_harness::plugin::{Pack, PackInfo};
use runvil_journal::{ForkPoint, StopCondition};
use tempfile::TempDir;

use super::*;
use crate::{InputSource, ReplaySpec, RunOutcome, RunRequest, execute};

fn docs(set: &PluginSet, words: &[&str]) -> String {
    let topics = words
        .iter()
        .map(|word| (*word).to_owned())
        .collect::<Vec<_>>();
    render(set, &topics).unwrap()
}

#[test]
fn aliases_share_pages_without_duplicates() {
    let (set, _) = PluginSet::builder().build();
    for &(key, aliases) in KEYWORDS {
        let expected = docs(&set, &[key]);
        assert!(!expected.is_empty(), "{key}");
        for alias in aliases {
            assert_eq!(docs(&set, &[alias]), expected, "{alias}");
        }
        assert_eq!(docs(&set, aliases), expected, "{key}");
    }
    assert_eq!(docs(&set, &["help"]), docs(&set, &[]));
    assert_eq!(
        docs(&set, &["model-card"]),
        include_str!("../../../../../docs/model-card.md")
    );
    let replay = docs(&set, &["replay"]);
    for key in [
        "runvil_step",
        "runvil_continue",
        "until_before",
        "until-before",
        "--until-before",
        "agent/replay",
    ] {
        assert_eq!(docs(&set, &[key]), replay, "{key}");
    }
    assert!(!replay.contains("runvil_step"));
    assert!(!replay.contains("runvil_continue"));
    assert_eq!(
        docs(
            &set,
            &["runvil/cli", "replay", "all", "runvil_replay", "engine/var"]
        ),
        docs(&set, &["all"])
    );
}

#[test]
fn practices_replays_the_saved_edit_on_both_core_builds() {
    let (set, _) = PluginSet::builder().build();
    for topic in ["practices", "all"] {
        let page = docs(&set, &[topic]);
        assert!(page.contains("runvil replay 1 digest.md --until-after Summarize"));
    }
}

#[test]
fn every_command_tool_and_option_resolves() {
    let (set, _) = PluginSet::builder().build();
    let index = docs(&set, &[]);
    for op in operations() {
        assert!(index.contains(&format!("`{}`", op.name)));
        let tool = op.tool_name();
        let page = docs(&set, &[op.name]);
        assert_eq!(docs(&set, &[&tool]), page);
        assert_eq!(docs(&set, &[&format!("agent/{}", op.name)]), page);
        assert!(page.contains(op.description));
        assert!(page.contains(&format!("{tool}(")));
        assert!(page.contains(&format!("runvil daemon {}", op.name)));
        for opt in &op.options {
            assert!(page.contains(opt.help), "{} {}", op.name, opt.name);
            assert!(agent_topic(opt.name).is_some(), "{}", opt.name);
            assert!(agent_topic(&opt.name.replace('_', "-")).is_some());
        }
    }
}

#[test]
fn mixed_topics_validate_misses_before_rendering() {
    let (set, _) = PluginSet::builder().build();
    for (bad, suggestion) in [
        ("replai", "replay"),
        ("runvil_inspec", "runvil_inspect"),
        ("engine/model", "engine/models"),
    ] {
        let err = render(&set, &["all".into(), "jobs".into(), bad.into()]).unwrap_err();
        assert_eq!(err.facts[&ErrorFact::Name], bad);
        assert_eq!(err.facts[&ErrorFact::Reason], "help_scope");
        assert!(err.message.contains(&format!("`{suggestion}`")), "{err}");
        assert!(err.prose.contains("engine") && err.prose.contains("jobs"));
    }
}

#[test]
fn exact_pack_and_tool_names_win_and_core_keeps_deduplicating() {
    let (set, _) = PluginSet::builder()
        .with_plugin(runvil_plugin_sdk::entry::<std_plugin::Std>)
        .with_rust_plugin(|registry| {
            registry.insert(
                PackInfo::new("vendor/replay").help("Custom replay Pack"),
                |_: &runvil_types::PackId| -> Result<Arc<dyn Pack>, _> {
                    panic!("rendering help must not attach the vendor Pack")
                },
            )
        })
        .build();
    let pack = docs(&set, &["replay"]);
    assert!(pack.contains("Custom replay Pack"));
    assert_eq!(docs(&set, &["vendor/replay"]), pack);
    let agent = docs(&set, &["agent/replay"]);
    assert!(agent.contains("runvil_replay"));
    assert_eq!(
        docs(&set, &["std/read"]),
        runvil_harness::help(&set, &[HelpScope::Topic("std/read")]).unwrap()
    );
    assert_eq!(
        docs(
            &set,
            &[
                "engine/var",
                "std/read",
                "replay",
                "engine",
                "std",
                "step",
                "agent/replay"
            ]
        ),
        docs(&set, &["vendor/replay", "engine", "std", "runvil_replay"])
    );
}

#[test]
fn daemon_reference_distinguishes_handles_from_optional_selectors() {
    for (verb, name, expected) in [
        ("close", "workspace_id", "WORKSPACE_ID"),
        ("get-workspace", "workspace_id", "WORKSPACE_ID"),
        ("run", "workspace_id", "--workspace-id"),
        ("run", "prompt", "PROMPT"),
        ("doc", "topics", "TOPIC..."),
        ("get-job", "job_id", "JOB_ID"),
        ("get-job", "retry_key", "--retry-key"),
    ] {
        let option = operation(verb).unwrap().option(name).unwrap();
        assert_eq!(super::cli_argument(option), expected, "{verb}.{name}");
    }
}

#[test]
fn tool_examples_match_the_catalog() {
    let (set, _) = PluginSet::builder().build();
    let manual = docs(&set, &["all"]);
    for snippet in manual.split('`') {
        let Some((tool, json)) = snippet.strip_suffix(')').and_then(|s| s.split_once('(')) else {
            continue;
        };
        let Some(verb) = tool.strip_prefix("runvil_") else {
            continue;
        };
        let op = operation(&verb.replace('_', "-")).unwrap();
        let mut args: serde_json::Map<String, Value> = serde_json::from_str(json).unwrap();
        if args.get("retry_key").and_then(Value::as_str) == Some("KEY") {
            args.insert(
                "retry_key".into(),
                "241dae51-988c-4cbf-9ba7-f062268afd05".into(),
            );
        }
        assert_eq!(op.validate(&args), Ok(()), "{snippet}");
    }
}

#[tokio::test]
async fn edit_the_quickstart_prompt_after_the_recorded_pause() {
    let (set, _) = PluginSet::builder().build();
    let card = docs(&set, &["prompt"]).replace("\r\n", "\n");
    let (_, body) = card.split_once("````markdown\n").unwrap();
    let (source, _) = body.split_once("````").unwrap();
    let temp = TempDir::new().unwrap();
    let prompt = temp.path().join("hello.md");
    fs::write(&prompt, source).unwrap();
    let mut req = RunRequest::file(&prompt);
    req.plugins.no_default = true;
    req.input = Some(InputSource::Inline("Ada".into()));
    req.model.offline = true;
    req.journal.journal = Some(temp.path().join("runs.db"));
    req.journal.stop = Some(StopCondition::AfterSection {
        section: "Prepare".into(),
        task_id: None,
    });
    let RunOutcome::Paused { run_id, .. } = execute(req.clone()).await.unwrap() else {
        panic!("expected the pause after Prepare");
    };
    fs::write(&prompt, source.replace("Hello,", "Welcome,")).unwrap();
    req.input = None;
    req.journal.stop = None;
    req.journal.replay = Some(ReplaySpec {
        parent_run_id: run_id,
        fork_point: ForkPoint::AfterSection {
            section: "Prepare".into(),
            task_id: None,
            occurrence: 1,
        },
    });
    let RunOutcome::Completed {
        output: Some(output),
        run_id: Some(child),
        ..
    } = execute(req).await.unwrap()
    else {
        panic!("expected an edited child");
    };
    assert_ne!(child, run_id);
    assert_eq!(output.trim(), "Welcome, Ada!");
}
