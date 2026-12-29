use std::any::Any;
use std::collections::HashMap;
use std::sync::Arc;

use keyring_core::api::CredentialStoreApi;
use keyring_core::{CredentialStore, Entry, Error, Result};
use windows_native_keyring_store::Store;

/// The Windows Credential Manager. An entry is called `<identifier>/<owner id>/<name>` and stays on this PC.
pub fn make_store(identifier: &str) -> Result<Arc<CredentialStore>> {
    Ok(Arc::new(LocalStore {
        identifier: identifier.to_owned(),
        windows: Store::new()?,
    }))
}

struct LocalStore {
    identifier: String,
    windows: Arc<Store>,
}

impl CredentialStoreApi for LocalStore {
    fn vendor(&self) -> String {
        self.windows.vendor()
    }

    fn id(&self) -> String {
        self.windows.id()
    }

    fn build(&self, owner: &str, name: &str, _: Option<&HashMap<&str, &str>>) -> Result<Entry> {
        let target = format!("{}/{owner}/{name}", self.identifier);
        // The default is `Enterprise`, which may copy an entry to other PCs.
        let modifiers = HashMap::from([("target", target.as_str()), ("persistence", "Local")]);
        self.windows.build(owner, name, Some(&modifiers))
    }

    /// Every entry of this app and no other, whatever is asked for.
    fn search(&self, _: &HashMap<&str, &str>) -> Result<Vec<Entry>> {
        let is_plain = |sign: char| sign.is_ascii_alphanumeric() || "-.".contains(sign);
        if self.identifier.is_empty() || !self.identifier.chars().all(is_plain) {
            let words = "has a sign that is special in a pattern";
            return Err(Error::Invalid(self.identifier.clone(), words.to_owned()));
        }
        let pattern = format!("^{}/", self.identifier.replace('.', "\\."));
        self.windows
            .search(&HashMap::from([("pattern", pattern.as_str())]))
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Removes the entry from this PC also when an assertion fails.
    struct Cleanup(Entry);

    impl Drop for Cleanup {
        fn drop(&mut self) {
            let _ = self.0.delete_credential();
        }
    }

    #[test]
    fn the_real_store_keeps_an_entry_on_this_pc_under_the_name_of_the_app() {
        let identifier = "io.github.project-com.desktop.dev";
        let owner = format!("test-{}", std::process::id());
        let store = make_store(identifier).unwrap();
        let open = || Entry::new_in_store(&store, &owner, "made-up").unwrap();
        let _cleanup = Cleanup(open());

        assert!(matches!(open().get_secret(), Err(Error::NoEntry)));
        open().set_secret(b"made-up value").unwrap();
        assert_eq!(open().get_secret().unwrap(), b"made-up value");

        // As Windows itself names it.
        let windows: Arc<CredentialStore> = Store::new().unwrap();
        let target = format!("{identifier}/{owner}/made-up");
        let by_name = HashMap::from([("target", target.as_str())]);
        let seen = Entry::new_in_store_with_modifiers(&windows, "", "", &by_name).unwrap();
        assert_eq!(seen.get_secret().unwrap(), b"made-up value");
        assert_eq!(seen.get_attributes().unwrap()["persistence"], "Local");

        open().delete_credential().unwrap();
        assert!(matches!(open().get_secret(), Err(Error::NoEntry)));
    }

    #[test]
    fn a_search_finds_the_entries_of_the_app_and_never_one_of_another() {
        let number = std::process::id();
        let identifier = format!("project-com.test-{number}");
        let make = |identifier: &str, owner: &str| {
            let store = make_store(identifier).unwrap();
            let entry = Entry::new_in_store(&store, owner, "made-up").unwrap();
            entry.set_secret(b"made-up value").unwrap();
            Cleanup(entry)
        };
        let own = [make(&identifier, "one"), make(&identifier, "two")];
        let others = [
            // Another sign where the name has a dot, more after the name, and the name in the middle.
            make(&format!("project-comXtest-{number}"), "one"),
            make(&format!("{identifier}.dev"), "one"),
            make(&format!("other.{identifier}"), "one"),
        ];

        let found = make_store(&identifier).unwrap().search(&HashMap::new());
        let found = found.unwrap();
        assert_eq!(found.len(), 2);
        for entry in found {
            entry.delete_credential().unwrap();
        }
        for Cleanup(entry) in &own {
            assert!(matches!(entry.get_secret(), Err(Error::NoEntry)));
        }
        for Cleanup(entry) in &others {
            assert_eq!(entry.get_secret().unwrap(), b"made-up value");
        }
        assert!(make_store("").unwrap().search(&HashMap::new()).is_err());
        assert!(make_store("a|b").unwrap().search(&HashMap::new()).is_err());
    }
}
