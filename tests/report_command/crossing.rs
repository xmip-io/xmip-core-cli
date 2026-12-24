//! A Quest that takes no parameter, as the Permission, Firewall & Proxy Report does
//! (ADR-0072, amendments 2026-12-08, 2026-12-09 and 2026-12-10): its rows shown as every Report's,
//! one opened in full by its name, and given a publication by its path, what
//! it counts each crossing's attempts from.

use serde_json::Value;
use xmip_core_cli::invocation::report_arguments::ReportAsk;

use super::{Directory, entries, text};

/// Probed for a node of a cluster's file, its rows shown under the
/// runtime's words for a row and its detail, one row opened in full, and a
/// row it does not hold refused.
#[test]
fn a_quest_taking_no_parameter_shows_its_rows_and_opens_one_in_full() {
    let audit = Directory::new("parameterless");
    let listing = audit.listing();
    let entry = entries(&listing)
        .into_iter()
        .find(|entry| {
            entry["levels"].is_array()
                && entry["row"] == "crossing"
                && entry["parameter"].is_null()
                && entry["available"] == true
                && entry["expect"].is_string()
        })
        .expect("a Quest built taking no parameter");
    let cluster = configure::fixture::test_cluster();
    let asked = ReportAsk {
        name: text(&entry, "name").to_string(),
        configuration: Some(cluster.path.display().to_string()),
        node: Some(cluster.with_role("receiving").name.clone()),
        ..ReportAsk::default()
    };

    let (exit, said, error) = audit.run(&asked, true);
    assert_eq!(exit, 0, "{error}");
    let probed: Value = serde_json::from_str(&said).expect("one document");
    assert_eq!(probed["row"], entry["row"]);
    assert!(probed["parameter"].is_null(), "{said}");
    let rows = probed["rows"].as_array().cloned().unwrap_or_default();
    assert!(!rows.is_empty(), "{said}");
    let first = text(&rows[0], "name").to_string();

    let (exit, said, _) = audit.run(&asked, false);
    assert_eq!(exit, 0);
    assert!(
        said.lines().any(|line| {
            let words: Vec<&str> = line.split_whitespace().collect();
            line.starts_with("  state ")
                && words.get(1) == Some(&text(&probed, "row"))
                && words.last() == Some(&text(&probed, "detail"))
        }),
        "{said}"
    );
    assert!(said.contains(&first), "{first} in {said}");

    let (exit, said, error) = audit.run(
        &ReportAsk {
            row: Some(first.clone()),
            ..asked.clone()
        },
        false,
    );
    assert_eq!(exit, 0, "{error}");
    assert!(said.contains(&format!("{first} (")), "{said}");

    let (exit, _, complaint) = audit.run(
        &ReportAsk {
            row: Some("the first".to_string()),
            ..asked.clone()
        },
        false,
    );
    assert_eq!(exit, 1);
    assert!(complaint.starts_with("REFUSED:"), "{complaint}");

    // Given a publication, by its path, it counts from it: its rows as
    // before, every row in the tally; one that cannot be read fails.
    let published = audit.0.join("published.xmip");
    let snapshot = observe::Snapshot::new();
    let written = observe::Publication::whole("a test", &cluster.scope(), &snapshot)
        .to_toml()
        .expect("the publication should be written");
    std::fs::write(&published, written).expect("published");
    let counting = ReportAsk {
        publication: Some(published.display().to_string()),
        ..asked.clone()
    };
    let (exit, said, error) = audit.run(&counting, true);
    assert_eq!(exit, 0, "{error}");
    let counted: Value = serde_json::from_str(&said).expect("one document");
    let tallied: u64 = counted["tally"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|count| count["count"].as_u64())
        .sum();
    let rows = counted["rows"].as_array().map_or(0, Vec::len);
    assert_eq!(counted["detail"], probed["detail"]);
    assert_eq!(u64::try_from(rows).ok(), Some(tallied));

    let missing = ReportAsk {
        publication: Some(audit.0.join("none.xmip").display().to_string()),
        ..asked
    };
    let (exit, _, complaint) = audit.run(&missing, false);
    assert_eq!(exit, 1);
    assert!(
        complaint.starts_with("FAILED: the publication"),
        "{complaint}"
    );
}
