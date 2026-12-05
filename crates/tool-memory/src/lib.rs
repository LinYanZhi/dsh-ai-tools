//! Local memory store for ai-tool. SQLite, no network, no credentials.
//! The public tool is generic; domain tags are part of the record, not separate databases.

use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use rusqlite::{params, Connection, OptionalExtension};

static SEQ: AtomicU64 = AtomicU64::new(1);

#[derive(Debug, Clone)]
pub struct MemoryRecord {
    pub id: String,
    pub title: String,
    pub text: String,
    pub kind: String,
    pub scope: String,
    pub tags: Vec<String>,
    pub status: String,
    pub created_at: i64,
    pub updated_at: i64,
}

pub struct Store {
    conn: Connection,
}

impl Store {
    pub fn open(path: &Path) -> Result<Self, String> {
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent).map_err(|e| format!("create db dir: {e}"))?;
            }
        }
        let conn = Connection::open(path).map_err(|e| format!("open db: {e}"))?;
        Self::init(conn)
    }

    pub fn open_in_memory() -> Result<Self, String> {
        let conn = Connection::open_in_memory().map_err(|e| format!("open db: {e}"))?;
        Self::init(conn)
    }

    fn init(conn: Connection) -> Result<Self, String> {
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS records (
                id TEXT PRIMARY KEY,
                title TEXT NOT NULL,
                text TEXT NOT NULL,
                kind TEXT NOT NULL,
                scope TEXT NOT NULL,
                tags TEXT NOT NULL,
                status TEXT NOT NULL,
                created_at INTEGER NOT NULL,
                updated_at INTEGER NOT NULL
            );
            CREATE INDEX IF NOT EXISTS idx_records_updated ON records(updated_at DESC);
            CREATE INDEX IF NOT EXISTS idx_records_status ON records(status);",
        )
        .map_err(|e| format!("init schema: {e}"))?;
        Ok(Self { conn })
    }

    pub fn add(
        &self,
        title: &str,
        text: &str,
        kind: &str,
        scope: &str,
        tags: &[String],
    ) -> Result<MemoryRecord, String> {
        if title.trim().is_empty() {
            return Err("title must not be empty".into());
        }
        if text.trim().is_empty() {
            return Err("text must not be empty".into());
        }
        let now = now_secs();
        let id = format!(
            "m-{}-{}-{}",
            now,
            std::process::id(),
            SEQ.fetch_add(1, Ordering::Relaxed)
        );
        let tags_csv = clean_tags(tags).join(",");
        self.conn
            .execute(
                "INSERT INTO records (id,title,text,kind,scope,tags,status,created_at,updated_at)
                 VALUES (?1,?2,?3,?4,?5,?6,'accepted',?7,?7)",
                params![id, title, text, kind, scope, tags_csv, now],
            )
            .map_err(|e| format!("insert: {e}"))?;
        self.get(&id)
    }

    pub fn get(&self, id: &str) -> Result<MemoryRecord, String> {
        let record = self
            .conn
            .query_row(
                "SELECT id,title,text,kind,scope,tags,status,created_at,updated_at
                 FROM records WHERE id=?1",
                params![id],
                row_to_record,
            )
            .optional()
            .map_err(|e| format!("query: {e}"))?;
        record.ok_or_else(|| format!("record not found: {id}"))
    }

    pub fn search(
        &self,
        query: &str,
        aud: Option<&str>,
        limit: usize,
    ) -> Result<Vec<MemoryRecord>, String> {
        let q = format!("%{}%", query.trim());
        let limit = limit.clamp(1, 500) as i64;
        let mut out = Vec::new();
        match aud {
            Some(aud) => {
                let aud_tag = format!("%aud:{}%", aud.trim());
                let mut stmt = self
                    .conn
                    .prepare(
                        "SELECT id,title,text,kind,scope,tags,status,created_at,updated_at
                         FROM records
                         WHERE status!='archived' AND (title LIKE ?1 OR text LIKE ?1 OR tags LIKE ?1)
                           AND tags LIKE ?2
                         ORDER BY updated_at DESC LIMIT ?3",
                    )
                    .map_err(|e| format!("prepare: {e}"))?;
                let rows = stmt
                    .query_map(params![q, aud_tag, limit], row_to_record)
                    .map_err(|e| format!("query: {e}"))?;
                for row in rows {
                    out.push(row.map_err(|e| format!("row: {e}"))?);
                }
            }
            None => {
                let mut stmt = self
                    .conn
                    .prepare(
                        "SELECT id,title,text,kind,scope,tags,status,created_at,updated_at
                         FROM records
                         WHERE status!='archived' AND (title LIKE ?1 OR text LIKE ?1 OR tags LIKE ?1)
                         ORDER BY updated_at DESC LIMIT ?2",
                    )
                    .map_err(|e| format!("prepare: {e}"))?;
                let rows = stmt
                    .query_map(params![q, limit], row_to_record)
                    .map_err(|e| format!("query: {e}"))?;
                for row in rows {
                    out.push(row.map_err(|e| format!("row: {e}"))?);
                }
            }
        }
        Ok(out)
    }

    pub fn list(&self, limit: usize, include_archived: bool) -> Result<Vec<MemoryRecord>, String> {
        let limit = limit.clamp(1, 500) as i64;
        let sql = if include_archived {
            "SELECT id,title,text,kind,scope,tags,status,created_at,updated_at
             FROM records ORDER BY updated_at DESC LIMIT ?1"
        } else {
            "SELECT id,title,text,kind,scope,tags,status,created_at,updated_at
             FROM records WHERE status!='archived' ORDER BY updated_at DESC LIMIT ?1"
        };
        let mut stmt = self
            .conn
            .prepare(sql)
            .map_err(|e| format!("prepare: {e}"))?;
        let rows = stmt
            .query_map(params![limit], row_to_record)
            .map_err(|e| format!("query: {e}"))?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row.map_err(|e| format!("row: {e}"))?);
        }
        Ok(out)
    }

    pub fn archive(&self, id: &str) -> Result<(), String> {
        let n = self
            .conn
            .execute(
                "UPDATE records SET status='archived', updated_at=?1 WHERE id=?2",
                params![now_secs(), id],
            )
            .map_err(|e| format!("archive: {e}"))?;
        if n == 0 {
            return Err(format!("record not found: {id}"));
        }
        Ok(())
    }
}

fn row_to_record(row: &rusqlite::Row<'_>) -> rusqlite::Result<MemoryRecord> {
    let tags: String = row.get(5)?;
    Ok(MemoryRecord {
        id: row.get(0)?,
        title: row.get(1)?,
        text: row.get(2)?,
        kind: row.get(3)?,
        scope: row.get(4)?,
        tags: tags
            .split(',')
            .filter(|v| !v.is_empty())
            .map(str::to_string)
            .collect(),
        status: row.get(6)?,
        created_at: row.get(7)?,
        updated_at: row.get(8)?,
    })
}

fn clean_tags(tags: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    for tag in tags {
        for part in tag.split(',') {
            let t = part.trim();
            if !t.is_empty() && !out.iter().any(|v| v == t) {
                out.push(t.to_string());
            }
        }
    }
    out
}

pub fn now_secs() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs() as i64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_search_archive() {
        let store = Store::open_in_memory().unwrap();
        let rec = store
            .add(
                "test",
                "罗小黑 下一季",
                "memo",
                "global",
                &["aud:personal".into(), "topic:anime".into()],
            )
            .unwrap();
        let found = store.search("罗小黑", Some("personal"), 10).unwrap();
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].id, rec.id);
        store.archive(&rec.id).unwrap();
        let found = store.search("罗小黑", Some("personal"), 10).unwrap();
        assert_eq!(found.len(), 0);
    }
}
