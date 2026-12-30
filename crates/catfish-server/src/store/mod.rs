mod append;

pub use append::{NewEvent, append, append_in};

pub static MIGRATOR: sqlx::migrate::Migrator = sqlx::migrate!();
