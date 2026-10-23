//! Identity sets for everyone at once (Analytics_Design §3.4): the
//! relation [`crate::progress::identity_set`] walks one learner at a time,
//! folded over the `learner_linked` events of one whole-table read.

use std::collections::{BTreeSet, HashMap, HashSet};

use serde::Serialize;
use serde_json::Value;

use crate::accounts::User;
use crate::progress::{is_team_id, Event, EventKind};

/// Data that shouldn't exist, counted for the freshness line (§3.4).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub struct Anomalies {
    /// Link components holding two or more user ids (`claim_link` makes a
    /// local id one user's, so this should be 0).
    pub shared_sets: usize,
    /// Learner ids with events that are in no user's set and aren't a
    /// table's `team:` id (the server stores events for linked ids only).
    pub unlinked_ids: usize,
}

/// One side of a link as the store's index reads it
/// (`json_extract(detail, '$.local_id')`): a string as itself, an object or
/// array as its JSON text, anything else (a number, `null`, missing) as no
/// id. Only a text value links ([`crate::progress::identity_set`]).
fn link_side(detail: &Value, key: &str) -> Option<String> {
    match detail.get(key)? {
        Value::String(s) => Some(s.clone()),
        v @ (Value::Object(_) | Value::Array(_)) => Some(v.to_string()),
        _ => None,
    }
}

/// A disjoint-set over ids.
#[derive(Default)]
struct Sets {
    index: HashMap<String, usize>,
    parent: Vec<usize>,
}

impl Sets {
    fn node(&mut self, id: &str) -> usize {
        if let Some(&i) = self.index.get(id) {
            return i;
        }
        let i = self.parent.len();
        self.parent.push(i);
        self.index.insert(id.to_string(), i);
        i
    }

    fn root(&mut self, mut i: usize) -> usize {
        while self.parent[i] != i {
            self.parent[i] = self.parent[self.parent[i]];
            i = self.parent[i];
        }
        i
    }

    fn join(&mut self, a: &str, b: &str) {
        let (a, b) = (self.node(a), self.node(b));
        let (ra, rb) = (self.root(a), self.root(b));
        if ra != rb {
            self.parent[ra] = rb;
        }
    }
}

/// User id → the ids [`crate::progress::identity_set`] would give that
/// user (the user first, the rest sorted), for every user at once, from
/// the `learner_linked` events among `events`. A link joins
/// `detail.local_id` and `detail.server_id` when both are text and
/// neither is a `team:` id (P2), transitively. Also the anomalies.
pub fn identity_sets(
    events: &[Event],
    users: &[User],
) -> (HashMap<String, Vec<String>>, Anomalies) {
    let mut sets = Sets::default();
    for e in events.iter().filter(|e| e.kind == EventKind::LearnerLinked) {
        let (Some(local), Some(server)) = (
            link_side(&e.detail, "local_id"),
            link_side(&e.detail, "server_id"),
        ) else {
            continue;
        };
        if !is_team_id(&local) && !is_team_id(&server) {
            sets.join(&local, &server);
        }
    }
    let mut members: HashMap<usize, BTreeSet<String>> = HashMap::new();
    let ids: Vec<(String, usize)> = sets.index.iter().map(|(k, &v)| (k.clone(), v)).collect();
    for (id, i) in ids {
        let r = sets.root(i);
        members.entry(r).or_default().insert(id);
    }
    let mut users_in: HashMap<usize, usize> = HashMap::new();
    let mut out = HashMap::with_capacity(users.len());
    let mut owned: HashSet<String> = HashSet::new();
    for u in users {
        let group = match sets.index.get(&u.id).copied() {
            Some(i) => {
                let r = sets.root(i);
                *users_in.entry(r).or_default() += 1;
                members.get(&r).cloned().unwrap_or_default()
            }
            None => BTreeSet::new(),
        };
        let mut set = vec![u.id.clone()];
        set.extend(group.into_iter().filter(|id| *id != u.id));
        owned.extend(set.iter().cloned());
        out.insert(u.id.clone(), set);
    }
    let unlinked: HashSet<&str> = events
        .iter()
        .map(|e| e.learner_id.as_str())
        .filter(|id| !is_team_id(id) && !owned.contains(*id))
        .collect();
    let anomalies = Anomalies {
        shared_sets: users_in.values().filter(|&&n| n >= 2).count(),
        unlinked_ids: unlinked.len(),
    };
    (out, anomalies)
}
