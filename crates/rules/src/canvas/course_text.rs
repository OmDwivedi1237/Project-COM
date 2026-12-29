//! Links in the texts of a course. The texts come from outside: they are searched here, and never run.
use std::collections::BTreeSet;

const QUOTES: [char; 2] = ['"', '\''];

/// The numbers in links like `/courses/101/files/55` and `/courses/101/files?preview=55`. A link to another site doesn't count.
pub fn find_file_ids(html: &str, origin: &str) -> BTreeSet<u64> {
    let paths = html
        .split(QUOTES)
        .filter_map(|link| find_path(link, origin));
    paths
        .filter_map(|path| {
            let path = path.split('#').next()?;
            let (path, query) = path.split_once('?').unwrap_or((path, ""));
            let id = if path.ends_with("/files") {
                let mut options = query.split(['&', ';']);
                options.find_map(|option| option.strip_prefix("preview="))?
            } else {
                path.split_once("/files/")?.1.split('/').next()?
            };
            id.parse().ok()
        })
        .collect()
}

/// Canvas signs the address of a file anew in every answer. Left in the text, it would be a change at every sync.
// shortcut: only `verifier`, and only on the saved origin. Another signed address in a text shows as a change at every
// sync, until 0A shows which others there are.
pub fn drop_signatures(html: &str, origin: &str) -> String {
    let parts = html.split_inclusive(QUOTES);
    parts
        .map(|part| match find_path(part, origin) {
            Some(_) => drop_signature(part),
            None => part.to_owned(),
        })
        .collect()
}

fn drop_signature(link: &str) -> String {
    let names = ["?verifier=", "&verifier=", ";verifier="];
    let Some(before) = names.iter().find_map(|name| link.find(name)) else {
        return link.to_owned();
    };
    let (kept, signature) = link.split_at(before + 1);
    let end = signature.find(['&', '#', '"', '\'']);
    let rest = &signature[end.unwrap_or(signature.len())..];
    let next = rest.strip_prefix("&amp;").or(rest.strip_prefix('&'));
    format!("{kept}{}", next.unwrap_or(rest))
}

/// What stands behind the saved origin, or `None` for every other place. A browser reads `//` and `/\` as another host.
fn find_path<'a>(link: &'a str, origin: &str) -> Option<&'a str> {
    let link = link.trim_start();
    let path = link.strip_prefix(origin).unwrap_or(link);
    let is_path = path.starts_with('/') && !path.starts_with("//") && !path.starts_with("/\\");
    is_path.then_some(path)
}
