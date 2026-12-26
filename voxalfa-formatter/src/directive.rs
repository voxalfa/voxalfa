pub const SUB_DIRECTIVES: &[&str] = &[
    "@page",
    "@header",
    "@footer",
    "@system",
    "@style",
    "@key",
    "@tempo",
    "@verses",
    "@voice",
    "@midi",
    "@header-row",
    "@extra-row",
    "@footer-row",
];

pub fn format_directive(input: &str) -> Option<String> {
    let input = input.trim();
    let rest = input.strip_prefix(";;")?.trim_start();
    let rest = rest.strip_prefix('@')?;
    let name_end = rest.find(char::is_whitespace).unwrap_or(rest.len());
    let name = &rest[..name_end];

    if name.is_empty() {
        return None;
    }

    let value = rest[name_end..].trim();

    if value.is_empty() {
        return Some(format!(";; @{name}"));
    }

    if split_top_level(value, '=').len() < 2 {
        return Some(format!(";; @{name} {}", value));
    }

    let mut assignments = Vec::new();

    for assignment in split_top_level(value, '|') {
        if !assignment.trim().is_empty() {
            assignments.push(format_assignment(assignment)?);
        }
    }

    if assignments.is_empty() {
        Some(format!(";; @{name}"))
    } else {
        Some(format!(";; @{name} {}", assignments.join(" | ")))
    }
}

fn format_assignment(input: &str) -> Option<String> {
    let (key, value) = input.trim().split_once('=')?;
    let key = key.trim();

    if key.is_empty() {
        None
    } else {
        Some(format!("{key}={}", format_value(value)))
    }
}

fn format_value(input: &str) -> String {
    let input = input.trim();

    let inner_value = input
        .strip_prefix('{')
        .and_then(|value| value.strip_suffix('}'));

    let Some(inner) = inner_value else {
        return input.to_string();
    };

    if split_top_level(inner, ',').len() > 1 {
        let values = split_top_level(inner, ',')
            .into_iter()
            .map(str::trim)
            .collect::<Vec<_>>()
            .join(",");

        format!("{{{values}}}")
    } else {
        format!("{{{}}}", inner.trim())
    }
}

fn split_top_level(input: &str, separator: char) -> Vec<&str> {
    let mut result = Vec::new();
    let mut start = 0;
    let mut quoted = false;

    for (index, ch) in input.char_indices() {
        match ch {
            '"' => quoted = !quoted,
            _ if !quoted && ch == separator => {
                result.push(&input[start..index]);
                start = index + ch.len_utf8();
            }
            _ => {}
        }
    }

    result.push(&input[start..]);
    result
}
