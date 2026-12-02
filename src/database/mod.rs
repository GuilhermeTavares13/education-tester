use rusqlite::{Connection, OpenFlags};

const LIBRARY_PATH: &str = "data/library.sqlite3";

pub(crate) fn load_profile_names() -> rusqlite::Result<Vec<String>> {
    let database = Connection::open_with_flags(LIBRARY_PATH, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    query_profile_names(&database)
}

pub(crate) fn save_profile(name: &str) -> rusqlite::Result<Vec<String>> {
    let mut database =
        Connection::open_with_flags(LIBRARY_PATH, OpenFlags::SQLITE_OPEN_READ_WRITE)?;
    let transaction = database.transaction()?;
    transaction.execute("INSERT INTO Profile (name) VALUES (?1)", [name])?;
    let names = query_profile_names(&transaction)?;
    transaction.commit()?;
    Ok(names)
}

fn query_profile_names(database: &Connection) -> rusqlite::Result<Vec<String>> {
    let mut statement = database
        .prepare("SELECT COALESCE(NULLIF(name, ''), 'Unnamed profile') FROM Profile ORDER BY ID")?;
    let names = statement.query_map([], |row| row.get(0))?;
    names.collect()
}
