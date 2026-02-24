use serde::Serialize;
use std::collections::HashMap;

#[derive(Clone, Serialize)]
pub struct User {
    pub id: u64,
    pub name: &'static str,
}

pub struct UserStore {
    users: HashMap<u64, User>,
}

impl UserStore {
    pub fn new() -> Self {
        let mut users = HashMap::new();
        users.insert(1, User { id: 1, name: "Alice" });
        users.insert(2, User { id: 2, name: "Bob" });
        users.insert(3, User { id: 3, name: "Charlie" });
        Self { users }
    }
    pub fn get(&self, id: u64) -> Option<&User> {
        self.users.get(&id)
    }
}
