//! A Quest that takes no parameter and reads at two levels, as the Firewall
//! Report does (ADR-0072, amendment 2026-12-08): its rows shown by its own
//! columns, each already in full, and given a publication by its path, what
//! it counts each crossing's attempts from.

use serde_json::Value;
use xmip_core_cli::invocation::report_arguments::ReportAsk;

use super::{Directory, entries, headed, text};

/// Probed for a node of a cluster's file, its rows shown by its own
/// columns, and a row named refused, since each is already in full.
#[test]
fn a_quest_taking_no_parameter_shows_its_rows_by_its_columns_and_opens_none() {
    let audit = Directory::new("parameterless");
    let listing = audit.listing();
    let entry = entries(&listing)
        .into_iter()
        .find(|entry| {
            entry["levels"]
                .as_array()
                .is_some_and(|levels| levels.len() == 2)
                && entry["parameter"].is_null()
                && entry["available"] == true
        })
        .expect("a Quest of two levels taking no parameter");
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

    let (exit, said, _) = audit.run(&asked, false);
    assert_eq!(exit, 0);
    assert!(headed(&said, &probed), "{said}");
    for column in probed["columns"].as_array().into_iter().flatten() {
        let cell = xmip_core_cli::text_table::cell(&rows[0][text(column, "key")]);
        assert!(said.contains(&cell), "{cell} in {said}");
    }

    let (exit, _, complaint) = audit.run(
        &ReportAsk {
            row: Some("the first".to_string()),
            ..asked.clone()
        },
        false,
    );
    assert_eq!(exit, 1);
    assert!(complaint.starts_with("REFUSED:"), "{complaint}");

    // Given a publication, by its path, it counts from it: its columns as
    // before, every row in the tally; one that cannot be read fails.
    let published = audit.0.join("published.xmip");
    let snapshot = observe::Snapshot::new();
    let written = observe::Publication::whole("a test", &cluster.scope(), &snapshot).to_toml();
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
    assert_eq!(counted["columns"], probed["columns"]);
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
