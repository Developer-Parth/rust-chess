use rust_chess::status::*;

#[test]
fn material_diff_empty_log_is_zero() {
    assert_eq!(material_diff(&[]), 0);
}

#[test]
fn material_diff_counts_captures_by_side() {
    let log = vec![
        ("e4".to_string(), None),
          ("d5".to_string(),  None),
        ("exd5".to_string(), Some('P')),
        ("Qxd5".to_string(), Some('N')),
    ];

    assert_eq!(material_diff(&log), -2);
}


#[test]

fn captured_summary_orders_and_repeats() {
    assert_eq!(captured_summary(&['P', 'Q', 'P']), "QPP".to_string());
}

     