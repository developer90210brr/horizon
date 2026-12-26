fn returned(value: usize) -> usize {
    fnr_bare_macro::note(&format!("RETURN failed_stop_saves_among: {value}"));
    value
}
