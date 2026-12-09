fn main() {
    let text = include_str!("../../../fixtures/swappable.arrangement");
    let error = ikigai_sexpr::arrangement_to_topology(text).unwrap_err();
    assert!(error.reason.contains("unknown form `(swappable …)`"), "{error}");
    println!("{error}");
}
