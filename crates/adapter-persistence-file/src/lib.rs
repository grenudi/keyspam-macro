//! Loads/saves profiles from a directory. First approximation: it returns a
//! built-in demo profile. Later, `load_active` deserializes a file — and that is
//! exactly where serde/TOML belong, so the on-disk format can change without the
//! domain ever noticing.

use std::path::PathBuf;

use domain::{Action, Key, Profile, ProfileStore, Result, Rule, Trigger};

pub struct FileProfileStore {
    directory: PathBuf,
}

impl FileProfileStore {
    pub fn in_directory(directory: impl Into<PathBuf>) -> Self {
        Self {
            directory: directory.into(),
        }
    }
}

impl ProfileStore for FileProfileStore {
    fn load_active(&self) -> Result<Profile> {
        // Demo: pressing 'a' bursts Left-Alt three times — the original
        // keyspam behaviour, now expressed as a domain rule.
        Ok(Profile {
            name: format!("demo (from {})", self.directory.display()),
            rules: vec![Rule {
                trigger: Trigger::OnKeyDown(Key(30)),
                action: Action::Spam {
                    key: Key(56),
                    times: 3,
                },
            }],
        })
    }
}
