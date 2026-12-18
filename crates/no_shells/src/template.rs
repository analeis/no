/// Replaces `{{name}}` placeholders in a shell template.
#[must_use]
pub fn render(template: &str, values: &[(&str, &str)]) -> String {
    values
        .iter()
        .fold(template.to_string(), |text, (key, value)| {
            text.replace(&format!("{{{{{key}}}}}"), value)
        })
}

#[cfg(test)]
mod tests {
    use super::render;

    #[test]
    fn replaces_every_placeholder() {
        let template = "command {{binary}} {{placeholder}} {{binary}}";
        assert_eq!(
            render(template, &[("binary", "no"), ("placeholder", "ARGS")]),
            "command no ARGS no"
        );
    }

    #[test]
    fn keeps_unknown_placeholders() {
        assert_eq!(
            render("a {{known}} b {{other}}", &[("known", "1")]),
            "a 1 b {{other}}"
        );
    }
}
