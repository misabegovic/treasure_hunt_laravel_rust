/// Splits a comma-separated form field, such as tags or hints, into trimmed, non-empty items.
pub fn split_list(text: Option<&str>) -> Vec<String> {
    text.unwrap_or_default()
        .split(',')
        .map(str::trim)
        .filter(|item| !item.is_empty())
        .map(str::to_owned)
        .collect()
}

/// Splits pasted email addresses on newlines, commas, or semicolons, dropping blanks and duplicates.
pub fn split_emails(text: &str) -> Vec<String> {
    let mut emails: Vec<String> = Vec::new();
    for email in text
        .split(['\n', '\r', ',', ';'])
        .map(str::trim)
        .filter(|e| !e.is_empty())
    {
        if !emails.iter().any(|seen| seen == email) {
            emails.push(email.to_owned());
        }
    }
    emails
}
