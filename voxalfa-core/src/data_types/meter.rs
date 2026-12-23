pub fn is_valid_meter(value: &str) -> bool {
    let value = value.trim().trim_end_matches('.');

    if matches!(
        value,
        "S.M" | "C.M" | "L.M" | "P.M" | "S.M.D" | "C.M.D" | "L.M.D" | "P.M.D"
    ) {
        return true;
    }

    let parts: Vec<&str> = value.split('.').collect();
    let numbers = parts.strip_suffix(&["D"]).unwrap_or(&parts);

    numbers.len() >= 2
        && numbers
            .iter()
            .all(|part| part.parse::<u32>().is_ok_and(|number| number > 0))
}
