use nonce_tracker::jsonl::parse_object;
use nonce_tracker::Tracker;

fn line(address: &str, nonce: u64) -> String {
    format!("{{\"address\":\"{address}\",\"nonce\":{nonce}}}")
}

#[test]
fn sequential_nonces_produce_no_gaps() {
    let mut tracker = Tracker::new();
    for nonce in 0..5 {
        assert!(tracker.record("0xabc", nonce).is_none());
    }
    let report = tracker.report("0xabc").expect("account seen");
    assert_eq!(report.highest, 4);
    assert!(report.gaps.is_empty());
    assert_eq!(report.duplicates, 0);
}

#[test]
fn jump_reports_the_expected_range() {
    let mut tracker = Tracker::new();
    tracker.record("0xabc", 0);
    tracker.record("0xabc", 1);
    let gap = tracker.record("0xabc", 4).expect("gap detected");
    assert_eq!(gap.expected, 2);
    assert_eq!(gap.observed, 4);
    assert_eq!(gap.missing(), 2);
    assert_eq!(tracker.gap_count(), 1);
}

#[test]
fn late_records_count_as_duplicates() {
    let mut tracker = Tracker::new();
    for nonce in 0..3 {
        tracker.record("0xabc", nonce);
    }
    assert!(tracker.record("0xabc", 1).is_none());
    let report = tracker.report("0xabc").expect("account seen");
    assert_eq!(report.duplicates, 1);
    assert!(report.gaps.is_empty());
}

#[test]
fn accounts_are_tracked_independently() {
    let mut tracker = Tracker::new();
    tracker.record("0xabc", 0);
    tracker.record("0xdef", 7);
    let reports = tracker.reports();
    assert_eq!(reports.len(), 2);
    assert_eq!(reports[0].address, "0xabc");
    assert_eq!(reports[1].highest, 7);
}

#[test]
fn parser_reads_scalar_fields() {
    let fields = parse_object(&line("0xabc", 3)).expect("valid record");
    assert_eq!(fields.get("address").map(String::as_str), Some("0xabc"));
    assert_eq!(fields.get("nonce").map(String::as_str), Some("3"));
}

#[test]
fn parser_rejects_nested_payloads() {
    let nested = "{\"address\":\"0xabc\",\"meta\":{\"tag\":\"x\"}}";
    assert!(parse_object(nested).is_err());
}
