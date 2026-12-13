//! app/Http/Requests — `$request->validate([...])` in miniature.
//! Rules: `required`, `min:N`, `max:N`, `in:a,b,c` (character counts for min/max).

use std::collections::HashMap;

pub type Rules = &'static [(&'static str, &'static str)];

pub const STORE_TASK: Rules = &[
    ("title", "required|min:3|max:80"),
    ("priority", "required|in:high,medium,low"),
];

pub fn validate(input: &HashMap<String, String>, rules: Rules) -> Result<(), Vec<String>> {
    let errors: Vec<String> = rules
        .iter()
        .flat_map(|&(field, spec)| {
            let value = input.get(field).map_or("", |v| v.trim());
            spec.split('|').filter_map(move |rule| check(field, value, rule))
        })
        .collect();

    if errors.is_empty() { Ok(()) } else { Err(errors) }
}

fn check(field: &str, value: &str, rule: &str) -> Option<String> {
    let (name, arg) = rule.split_once(':').unwrap_or((rule, ""));

    // Like Laravel: only `required` applies to an empty field.
    if value.is_empty() && name != "required" {
        return None;
    }

    let len = value.chars().count();
    let num = || arg.parse::<usize>().expect("numeric rule argument");

    let (failed, message) = match name {
        "required" => (value.is_empty(), "is required".to_string()),
        "min" => (len < num(), format!("must be at least {arg} characters")),
        "max" => (len > num(), format!("may not be longer than {arg} characters")),
        "in" => (!arg.split(',').any(|opt| opt == value), format!("must be one of: {arg}")),
        other => panic!("unknown validation rule `{other}`"),
    };

    failed.then(|| format!("The {field} field {message}."))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input(pairs: &[(&str, &str)]) -> HashMap<String, String> {
        pairs.iter().map(|&(k, v)| (k.into(), v.into())).collect()
    }

    #[test]
    fn store_task_rules() {
        assert!(validate(&input(&[("title", "Ship it"), ("priority", "high")]), STORE_TASK).is_ok());

        // Blank title: only `required` fires, not `min`.
        let errors = validate(&input(&[("title", "   "), ("priority", "urgent")]), STORE_TASK).unwrap_err();
        assert_eq!(errors, ["The title field is required.", "The priority field must be one of: high,medium,low."]);

        let long = "x".repeat(81);
        let errors = validate(&input(&[("title", &long), ("priority", "low")]), STORE_TASK).unwrap_err();
        assert_eq!(errors, ["The title field may not be longer than 80 characters."]);
    }
}
