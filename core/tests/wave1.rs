use techr_core::*;

#[test]
fn moving_averages_align_warmup_and_preserve_gaps() {
    let data = [
        Some(1.),
        Some(2.),
        Some(3.),
        Some(4.),
        Some(5.),
        None,
        Some(7.),
    ];
    assert_eq!(
        round_vec(dema(&data, 2), 8),
        vec![
            None,
            None,
            Some(3.),
            Some(4.),
            Some(5.),
            None,
            Some(6.88888889)
        ]
    );
    assert_eq!(
        tema(&data[..5], 2),
        vec![None, None, None, Some(4.), Some(5.)]
    );
    assert_eq!(
        round_vec(hma(&data, 2), 8),
        vec![
            None,
            Some(2.33333333),
            Some(3.33333333),
            Some(4.33333333),
            Some(5.33333333),
            None,
            None
        ]
    );
    assert_eq!(
        vwma(&data, &[Some(1.); 7], 2),
        vec![None, Some(1.5), Some(2.5), Some(3.5), Some(4.5), None, None]
    );
    assert_eq!(vwma(&data, &[Some(0.); 7], 2), vec![None; 7]);
    for result in [
        hma(&data, 0),
        dema(&data, 0),
        tema(&data, 0),
        vwma(&data, &[], 2),
    ] {
        assert_eq!(result, vec![None; 7]);
    }
}
