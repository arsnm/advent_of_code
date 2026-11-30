#[test]
fn check_expected() {
    assert!(
        aoc::test::check_results(aoc_2026::register::register_runners, "expected.txt", false)
            .unwrap()
    );
}
