//! What an answer of Canvas means, before anything in it is used.

/// How long to wait before each new try when Canvas says "slower" and not for how long.
const WAITS_S: [u64; 5] = [2, 4, 8, 16, 32];
/// The number comes from outside, and nothing else is asked while the app waits.
const LONGEST_WAIT_S: u64 = 60;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    Good,
    /// Only a file may lead somewhere else.
    Redirect,
    Busy,
    /// Canvas has a problem of its own.
    Down,
    /// This login may not see this, or may see nothing any more.
    Refused,
    Missing,
    Unreadable,
}

pub fn judge_answer(status: u16, body: &[u8]) -> Verdict {
    match status {
        200..=299 => Verdict::Good,
        300..=399 => Verdict::Redirect,
        429 => Verdict::Busy,
        403 if says_rate_limit(body) => Verdict::Busy,
        401 | 403 => Verdict::Refused,
        404 => Verdict::Missing,
        500..=599 => Verdict::Down,
        _ => Verdict::Unreadable,
    }
}

fn says_rate_limit(body: &[u8]) -> bool {
    let words = String::from_utf8_lossy(body).to_lowercase();
    words.contains("rate limit")
}

/// `past_waits` is how often the app has waited for this request already. `None`: give up.
pub fn choose_wait_s(past_waits: usize, retry_after: Option<&str>) -> Option<u64> {
    let own = *WAITS_S.get(past_waits)?;
    // It can also be a date. Then our own time counts.
    let asked = retry_after.and_then(|text| text.trim().parse::<u64>().ok());
    Some(asked.unwrap_or(own).clamp(1, LONGEST_WAIT_S))
}

/// Else `find_next_page` could miss a next page that is there.
pub fn is_whole_link(link: &str) -> bool {
    let mut parts = link.split('<').skip(1).peekable();
    link.trim().is_empty() || parts.peek().is_some() && parts.all(|part| part.contains('>'))
}

/// The address behind `rel="next"` in a `Link` header: `<https://…?page=2>; rel="next", <…>; rel="last"`.
pub fn find_next_page(link: &str) -> Option<&str> {
    // An address may hold a comma, so the parts are cut at the brackets.
    link.split('<').skip(1).find_map(|part| {
        let (address, rest) = part.split_once('>')?;
        let mut options = rest.split([';', ',']).map(str::trim);
        let is_next = options.any(|option| {
            let Some((name, value)) = option.split_once('=') else {
                return false;
            };
            let mut names = value.trim().trim_matches('"').split_whitespace();
            name.trim().eq_ignore_ascii_case("rel")
                && names.any(|name| name.eq_ignore_ascii_case("next"))
        });
        is_next.then_some(address)
    })
}
