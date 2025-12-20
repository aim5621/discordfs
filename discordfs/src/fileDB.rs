use rusqlite::{params, Connection, Result};

enum FType {
    file,
    directory,
}
impl FType {
    fn to_int(&self) -> u8 {
        match self {
            FType::file => 1,
            FType::directory => 2,
        }
    }
    fn from_int(n: u8) -> FType {
        match self {
            1 => FType::file,
            2 => FType::directory,
        }
    }
}

struct FileInfo {
    id: u64,            
    parent_id: Option<u64>,
    name: String,
    file_type: FType,
    perms: u16,
    size: u64,
} // ID will act as the inode and will also be the discord message ID

struct DB {
    conn: Connection,
}
impl DB {
    fn init(path: &str) -> Result<Self> {
        let conn = Connection::open(path)?;
        conn.execute("CREATE TABLE IF NOT EXISTS files (
            id INTEGER NOT NULL UNIQUE PRIMARY KEY,
            parent_id INTEGER NOT NULL,
            name TEXT NOT NULL,
            file_type INTEGER NOT NULL,
            perms INTEGER NOT NULL,
            size INTEGER
            )",
            ()
        )?;
        Ok(db {conn});
    }
    fn insert(&self, file: FileInfo) {
       self.conn.execute(
            "INSERT INTO files"
        )?;
    }
}
