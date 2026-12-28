mod append;
mod read;

pub use append::{NewEvent, append, append_in};
pub use read::events_after;

pub static MIGRATOR: sqlx::migrate::Migrator = sqlx::migrate!();
