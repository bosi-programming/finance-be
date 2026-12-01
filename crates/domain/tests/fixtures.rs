use std::fs;
use std::path::Path;

use domain::{AllocationResult, AppState, allocate_budgets};
use serde::Deserialize;

#[derive(Deserialize)]
struct Fixture {
    state: AppState,
    expected: AllocationResult,
}

#[test]
fn every_fixture_gives_its_expected_result() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    let mut checked = 0;
    for entry in fs::read_dir(&dir).expect("fixtures dir") {
        let path = entry.expect("fixture entry").path();
        if path.extension().is_none_or(|ext| ext != "json") {
            continue;
        }
        let text = fs::read_to_string(&path).expect("fixture text");
        let fixture: Fixture = serde_json::from_str(&text)
            .unwrap_or_else(|error| panic!("{}: {error}", path.display()));
        let result = allocate_budgets(fixture.state.salary, &fixture.state.budgets);
        assert_eq!(result, fixture.expected, "{}", path.display());
        checked += 1;
    }
    assert!(checked >= 3, "only {checked} fixtures found");
}
