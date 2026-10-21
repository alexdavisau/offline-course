//! Who a course rule names (Plan 2e): a person here; a standing group
//! joins in Task 8 Step 6 (Alex Q3). [`includes`] is the only place
//! membership is decided, so visibility and assignment can never
//! disagree about who a target reaches.

use serde::{Deserialize, Serialize};

/// One target of a visibility rule (and, from Task 8, an assignment),
/// stored as `{"user": "<user id>"}`.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Target {
    /// One account, by its user id.
    User(String),
}

/// Whether `target` reaches the account `user` (a user id).
pub fn includes(target: &Target, user: &str) -> bool {
    match target {
        Target::User(id) => id == user,
    }
}
