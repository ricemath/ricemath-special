//! Evidence inventory and grade consistency for the independent final recheck.

#[test]
fn final_grade_matches_open_findings() {
    let report = include_str!("../../docs/sverif/report.md");
    let current = report
        .split("## Independent final recheck")
        .nth(1)
        .expect("current recheck");
    let mut lowest = 'A';
    let mut count = 0;
    for row in current.lines().filter(|line| {
        line.strip_prefix("| F")
            .is_some_and(|rest| rest.starts_with(|c: char| c.is_ascii_digit()))
    }) {
        let cells: Vec<_> = row.split('|').map(str::trim).collect();
        assert!(cells.len() >= 6, "finding row: {row}");
        assert!(
            cells[4].contains('`'),
            "missing reproducible evidence: {row}"
        );
        match cells[2] {
            "closed" => assert_eq!(cells[3], "A"),
            "open" => {
                let grade = cells[3].chars().next().expect("grade");
                assert!((('B')..='F').contains(&grade));
                lowest = lowest.max(grade);
            }
            _ => panic!("unknown finding status: {row}"),
        }
        count += 1;
    }
    assert_eq!(count, 9);
    let last = report.lines().last().expect("grade line");
    let fields: Vec<_> = last.split_whitespace().collect();
    assert_eq!(fields.len(), 4);
    assert_eq!(fields[0], "SVERIF:");
    assert_eq!(fields[1], lowest.to_string());
    assert_eq!(fields[2], "2027-01-01");
    assert_eq!(fields[3], "99d43128bea571bf4e224d9bfd8876d50e1ef081");
}
