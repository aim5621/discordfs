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
        match n {
            1 => FType::file,
            2 => FType::directory,
        }
    }
}

pub struct FileInfo {
    pub id: u64,            
    pub parent_id: Option<u64>,
    pub name: String,
    pub file_type: FType,
    pub perms: u16,
    pub size: u64,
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
        Ok(db { conn });
    }
    fn insert(&self, file: FileInfo) {
       self.conn.execute(
            "INSERT INTO files (id, parent_id, name, file_type, perms, size)
            VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![file.id, file.parent_id, file.name, file.file_type, file.perms, file.size],
        )?;
        Ok(())
    }
    fn delete(&self, file: FileInfo) {
        self.conn.execute(
            "DELETE FROM files 
            WHERE id = ?1",
            params![file.id],
        )?;
        Ok(())
    }
}
