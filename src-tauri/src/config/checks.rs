const MIN_TEXT: usize = 2;
const MAX_TEXT: usize = 128;
const MAX_IMAGE_URL: usize = 256;
const MAX_BUTTON_URL: usize = 512;

pub fn check_text(label: &str, value: &str) -> Result<(), String>
{
    let len = value.chars().count();

    if (MIN_TEXT..=MAX_TEXT).contains(&len) {
        return Ok(());
    }
    Err(format!(
        "{label} must be between {MIN_TEXT} and {MAX_TEXT} characters."
    ))
}

fn is_link(value: &str, schemes: &[&str]) -> bool
{
    let rest = schemes.iter().find_map(|s| value.strip_prefix(s));

    rest.is_some_and(|r| !r.is_empty() && !r.starts_with('/'))
        && !value.contains(char::is_whitespace)
}

fn check_url(
    label: &str,
    value: &str,
    max: usize,
    schemes: &[&str],
) -> Result<(), String>
{
    if !is_link(value, schemes) {
        let expected = schemes.join(" or ");
        return Err(format!("{label} must be a link starting with {expected}."));
    }
    if value.len() > max {
        return Err(format!(
            "{label} is too long ({max} characters at most)."
        ));
    }
    Ok(())
}

pub fn check_image_url(value: &str) -> Result<(), String>
{
    check_url("Image", value, MAX_IMAGE_URL, &["https://"])
}

pub fn check_button_url(value: &str) -> Result<(), String>
{
    let schemes = ["https://", "http://"];

    check_url("Button link", value, MAX_BUTTON_URL, &schemes)
}
