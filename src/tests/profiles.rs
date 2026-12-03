use crate::database;
use rusqlite::Connection;
use std::{env, error::Error, fs, path::PathBuf, process, time::SystemTime};

#[test]
fn adding_a_profile_persists_its_name_and_id() -> Result<(), Box<dyn Error>> {
    let library = TestLibrary::new("add-profile")?;
    let path = library.path();

    let profiles = database::save_profile(&path, "Ada O'Neil")?;

    assert_eq!(profiles.len(), 1);
    assert_eq!(profiles[0].name, "Ada O'Neil");
    assert_eq!(database::load_profiles(&path)?, profiles);
    Ok(())
}

#[test]
fn deleting_a_profile_removes_only_the_requested_id() -> Result<(), Box<dyn Error>> {
    let library = TestLibrary::new("delete-profile")?;
    let path = library.path();
    database::save_profile(&path, "Same name")?;
    let before = database::save_profile(&path, "Same name")?;
    assert_eq!(before.len(), 2);

    let remaining = database::delete_profile(&path, before[1].id)?;

    assert_eq!(remaining.as_slice(), &before[..1]);
    assert_eq!(database::load_profiles(&path)?, remaining);
    Ok(())
}

struct TestLibrary {
    directory: PathBuf,
}

impl TestLibrary {
    fn new(test_name: &str) -> Result<Self, Box<dyn Error>> {
        let timestamp = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH)?;
        let directory = env::temp_dir().join(format!(
            "education-tester-{test_name}-{}-{}",
            process::id(),
            timestamp.as_nanos()
        ));
        fs::create_dir(&directory)?;
        let library = Self { directory };
        Connection::open(library.path())?.execute(
            "CREATE TABLE Profile (ID INTEGER PRIMARY KEY, name TEXT)",
            [],
        )?;
        Ok(library)
    }

    fn path(&self) -> PathBuf {
        self.directory.join("library.sqlite3")
    }
}

impl Drop for TestLibrary {
    fn drop(&mut self) {
        let _ = fs::remove_file(self.path());
        let _ = fs::remove_dir(&self.directory);
    }
}
