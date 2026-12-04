use time::{OffsetDateTime, format_description::well_known::Rfc3339};
use url::Url;

/// The masked form shown in the token list.
pub fn mask_token(value: &str) -> String {
    if value.is_empty() {
        return "—".into();
    }
    if value.len() <= 12 {
        return "•".repeat(value.len().max(4));
    }
    let start = value
        .char_indices()
        .nth(4)
        .map(|(index, _)| index)
        .unwrap_or(0);
    let end = value
        .char_indices()
        .rev()
        .nth(3)
        .map(|(index, _)| index)
        .unwrap_or(value.len());
    format!("{}••••{}", &value[..start], &value[end..])
}

/// A short label for a repository homepage: `owner/repo` on GitHub, otherwise
/// the host without `www.`.
pub fn homepage_label(value: &str) -> Option<String> {
    let url = Url::parse(value).ok()?;
    if !matches!(url.scheme(), "http" | "https") {
        return None;
    }
    let host = url.host_str()?.trim_start_matches("www.");
    if host.eq_ignore_ascii_case("github.com") {
        let parts: Vec<_> = url
            .path_segments()?
            .filter(|part| !part.is_empty())
            .collect();
        if parts.len() >= 2 {
            return Some(format!("{}/{}", parts[0], parts[1]));
        }
    }
    Some(host.to_owned())
}

pub fn parse_github_time(value: &str) -> OffsetDateTime {
    OffsetDateTime::parse(value, &Rfc3339).unwrap_or(OffsetDateTime::UNIX_EPOCH)
}

/// Relative time in Chinese. `now` is passed in so a batch of rows shares one
/// clock read.
pub fn relative_time(updated: OffsetDateTime, now: OffsetDateTime) -> String {
    let seconds = (now - updated).whole_seconds().max(0);
    match seconds {
        0..=59 => "刚刚".into(),
        60..=3599 => format!("{} 分钟前", seconds / 60),
        3600..=86_399 => format!("{} 小时前", seconds / 3600),
        86_400..=2_591_999 => format!("{} 天前", seconds / 86_400),
        2_592_000..=31_535_999 => format!("{} 个月前", seconds / 2_592_000),
        _ => format!("{} 年前", seconds / 31_536_000),
    }
}

pub fn absolute_time(value: OffsetDateTime) -> String {
    let format = time::macros::format_description!("[year]-[month]-[day] [hour]:[minute]");
    value.format(&format).unwrap_or_else(|_| "—".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use time::Duration;

    #[test]
    fn masks_tokens() {
        assert_eq!(mask_token(""), "—");
        assert_eq!(mask_token("short"), "•••••");
        assert_eq!(mask_token("ghp_1234567890abcdef"), "ghp_••••cdef");
    }

    #[test]
    fn labels_github_homepages_by_repository() {
        assert_eq!(
            homepage_label("https://github.com/owner/repo").as_deref(),
            Some("owner/repo")
        );
        assert_eq!(
            homepage_label("https://www.example.com/docs").as_deref(),
            Some("example.com")
        );
        assert_eq!(homepage_label("not a url"), None);
    }

    #[test]
    fn formats_relative_chinese_times() {
        let now = OffsetDateTime::from_unix_timestamp(1_700_000_000).unwrap();
        assert_eq!(relative_time(now - Duration::seconds(10), now), "刚刚");
        assert_eq!(relative_time(now - Duration::minutes(3), now), "3 分钟前");
        assert_eq!(relative_time(now - Duration::hours(5), now), "5 小时前");
        assert_eq!(relative_time(now - Duration::days(2), now), "2 天前");
    }
}
