//! Who the command runs as: the account's name, as a person who paused a
//! scope or an audit record names the user it ran as.

use std::sync::LazyLock;

/// The account's name, asked of the system once, the first time it is
/// wanted; empty where the system names none.
static NAME: LazyLock<String> = LazyLock::new(|| {
    let named = cfg_select! {
        windows => std::env::var("USERNAME").ok(),
        unix => nix::unistd::User::from_uid(nix::unistd::geteuid())
            .ok()
            .flatten()
            .map(|user| user.name)
            .or_else(|| std::env::var("USER").ok()),
        _ => std::env::var("USER").ok(),
    };
    named.unwrap_or_default()
});

/// The account this process runs as; empty where the system names none.
#[must_use]
pub fn name() -> &'static str {
    &NAME
}
