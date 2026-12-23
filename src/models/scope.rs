use super::*;

impl Me {
    /// Whether the session holds `scope`, e.g. `users:write`. A `:write` includes its `:read`,
    /// and no scopes at all means unrestricted.
    pub fn has_scope(&self, scope: &str) -> bool {
        self.scopes.is_empty()
            || self.scopes.iter().any(|held| {
                held == scope
                    || scope
                        .strip_suffix(":read")
                        .is_some_and(|area| held.strip_suffix(":write") == Some(area))
            })
    }
}
