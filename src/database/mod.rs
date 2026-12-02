use rusqlite::{Connection, OpenFlags, Params};

const LIBRARY_PATH: &str = "data/library.sqlite3";

pub(crate) struct Profile {
    pub id: i64,
    pub name: String,
}

pub(crate) fn load_profiles() -> rusqlite::Result<Vec<Profile>> {
    let database = Connection::open_with_flags(LIBRARY_PATH, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    query_profiles(&database)
}

pub(crate) fn save_profile(name: &str) -> rusqlite::Result<Vec<Profile>> {
    update_profiles("INSERT INTO Profile (name) VALUES (?1)", [name])
}

pub(crate) fn delete_profile(id: i64) -> rusqlite::Result<Vec<Profile>> {
    update_profiles("DELETE FROM Profile WHERE ID = ?1", [id])
}

fn update_profiles(sql: &str, params: impl Params) -> rusqlite::Result<Vec<Profile>> {
    let mut database =
        Connection::open_with_flags(LIBRARY_PATH, OpenFlags::SQLITE_OPEN_READ_WRITE)?;
    let transaction = database.transaction()?;
    transaction.execute(sql, params)?;
    let profiles = query_profiles(&transaction)?;
    transaction.commit()?;
    Ok(profiles)
}

fn query_profiles(database: &Connection) -> rusqlite::Result<Vec<Profile>> {
    let mut statement = database.prepare(
        "SELECT ID, COALESCE(NULLIF(name, ''), 'Unnamed profile') FROM Profile ORDER BY ID",
    )?;
    let profiles = statement.query_map([], |row| {
        Ok(Profile {
            id: row.get(0)?,
            name: row.get(1)?,
        })
    })?;
    profiles.collect()
}
