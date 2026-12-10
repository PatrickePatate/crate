use std::path::Path;

use rusqlite::types::Value;
use rusqlite::{params, Connection, OptionalExtension};

use crate::models::{NewVinylRecord, SortKey, Vinyl, VinylFilters, VinylUpdate};

const SELECT_COLS: &str = "id, discogs_id, artist, title, year, label, genres, cover_path, tracklist, \
                           spotify_album_id, purchase_date, condition, notes, added_at";

pub fn init(path: &Path) -> Result<Connection, String> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
    }
    let conn = Connection::open(path).map_err(|e| e.to_string())?;
    apply_schema(&conn)?;
    Ok(conn)
}

pub fn apply_schema(conn: &Connection) -> Result<(), String> {
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS vinyls (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            discogs_id INTEGER NOT NULL UNIQUE,
            artist TEXT NOT NULL,
            title TEXT NOT NULL,
            year INTEGER,
            label TEXT,
            genres TEXT NOT NULL DEFAULT '[]',
            cover_path TEXT,
            tracklist TEXT NOT NULL DEFAULT '[]',
            spotify_album_id TEXT,
            purchase_date TEXT,
            condition TEXT,
            notes TEXT,
            added_at TEXT NOT NULL DEFAULT (datetime('now'))
        );
        CREATE INDEX IF NOT EXISTS idx_vinyls_artist ON vinyls(artist);
        CREATE INDEX IF NOT EXISTS idx_vinyls_year ON vinyls(year);
        CREATE INDEX IF NOT EXISTS idx_vinyls_added ON vinyls(added_at);",
    )
    .map_err(|e| e.to_string())
}

fn row_to_vinyl(row: &rusqlite::Row) -> rusqlite::Result<Vinyl> {
    let genres: String = row.get("genres")?;
    let tracklist: String = row.get("tracklist")?;
    Ok(Vinyl {
        id: row.get("id")?,
        discogs_id: row.get("discogs_id")?,
        artist: row.get("artist")?,
        title: row.get("title")?,
        year: row.get("year")?,
        label: row.get("label")?,
        genres: serde_json::from_str(&genres).unwrap_or_default(),
        cover_path: row.get("cover_path")?,
        tracklist: serde_json::from_str(&tracklist).unwrap_or_default(),
        spotify_album_id: row.get("spotify_album_id")?,
        purchase_date: row.get("purchase_date")?,
        condition: row.get("condition")?,
        notes: row.get("notes")?,
        added_at: row.get("added_at")?,
        collection_ids: Vec::new(),
    })
}

pub fn insert(conn: &Connection, r: &NewVinylRecord) -> Result<Vinyl, String> {
    let genres = serde_json::to_string(&r.genres).map_err(|e| e.to_string())?;
    let tracklist = serde_json::to_string(&r.tracklist).map_err(|e| e.to_string())?;
    conn.execute(
        "INSERT INTO vinyls (discogs_id, artist, title, year, label, genres, cover_path, tracklist,
                             purchase_date, condition, notes)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
        params![
            r.discogs_id,
            &r.artist,
            &r.title,
            r.year,
            &r.label,
            genres,
            &r.cover_path,
            tracklist,
            &r.purchase_date,
            &r.condition,
            &r.notes
        ],
    )
    .map_err(|e| format!("insert vinyl: {e}"))?;
    let id = conn.last_insert_rowid();
    get(conn, id)?.ok_or_else(|| format!("vinyle {id} inséré mais introuvable"))
}

pub fn list(conn: &Connection, f: &VinylFilters) -> Result<Vec<Vinyl>, String> {
    let order = match f.sort.unwrap_or(SortKey::AddedAt) {
        SortKey::Artist => "artist COLLATE NOCASE, title COLLATE NOCASE",
        SortKey::Year => "year IS NULL, year, artist COLLATE NOCASE",
        SortKey::AddedAt => "added_at DESC, id DESC",
    };
    let sql = format!(
        "SELECT {SELECT_COLS} FROM vinyls
         WHERE (?1 IS NULL OR artist LIKE '%' || ?1 || '%' OR title LIKE '%' || ?1 || '%')
           AND (?2 IS NULL OR artist = ?2)
           AND (?3 IS NULL OR (year / 10) * 10 = ?3)
           AND (?4 IS NULL OR genres LIKE '%\"' || ?4 || '\"%')
         ORDER BY {order}"
    );
    let search = f
        .search
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let mut stmt = conn.prepare(&sql).map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map(params![search, f.artist, f.decade, f.genre], row_to_vinyl)
        .map_err(|e| e.to_string())?;
    rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())
}

pub fn get(conn: &Connection, id: i64) -> Result<Option<Vinyl>, String> {
    conn.query_row(
        &format!("SELECT {SELECT_COLS} FROM vinyls WHERE id = ?1"),
        params![id],
        row_to_vinyl,
    )
    .optional()
    .map_err(|e| e.to_string())
}

pub fn update(conn: &Connection, id: i64, u: &VinylUpdate) -> Result<Option<Vinyl>, String> {
    fn text(s: &str) -> Value {
        if s.is_empty() {
            Value::Null
        } else {
            Value::Text(s.to_string())
        }
    }
    let mut sets: Vec<&str> = vec![];
    let mut vals: Vec<Value> = vec![];
    if let Some(v) = &u.artist {
        sets.push("artist = ?");
        vals.push(text(v));
    }
    if let Some(v) = &u.title {
        sets.push("title = ?");
        vals.push(text(v));
    }
    if let Some(v) = u.year {
        sets.push("year = ?");
        vals.push(Value::Integer(v));
    }
    if let Some(v) = &u.label {
        sets.push("label = ?");
        vals.push(text(v));
    }
    if let Some(v) = &u.purchase_date {
        sets.push("purchase_date = ?");
        vals.push(text(v));
    }
    if let Some(v) = &u.condition {
        sets.push("condition = ?");
        vals.push(text(v));
    }
    if let Some(v) = &u.notes {
        sets.push("notes = ?");
        vals.push(text(v));
    }
    if !sets.is_empty() {
        let sql = format!("UPDATE vinyls SET {} WHERE id = ?", sets.join(", "));
        vals.push(Value::Integer(id));
        conn.execute(&sql, rusqlite::params_from_iter(vals.iter()))
            .map_err(|e| e.to_string())?;
    }
    get(conn, id)
}

pub fn delete(conn: &Connection, id: i64) -> Result<bool, String> {
    let n = conn
        .execute("DELETE FROM vinyls WHERE id = ?", params![id])
        .map_err(|e| e.to_string())?;
    Ok(n > 0)
}

pub fn set_spotify_album(
    conn: &Connection,
    id: i64,
    album_id: Option<String>,
) -> Result<Option<Vinyl>, String> {
    conn.execute(
        "UPDATE vinyls SET spotify_album_id = ?1 WHERE id = ?2",
        params![album_id, id],
    )
    .map_err(|e| e.to_string())?;
    get(conn, id)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rec(discogs_id: i64, artist: &str, title: &str, year: Option<i64>, genres: Vec<&str>) -> NewVinylRecord {
        NewVinylRecord {
            discogs_id,
            artist: artist.into(),
            title: title.into(),
            year,
            label: None,
            genres: genres.into_iter().map(String::from).collect(),
            cover_path: None,
            tracklist: vec![],
            purchase_date: None,
            condition: None,
            notes: None,
        }
    }

    fn setup() -> Connection {
        let conn = Connection::open_in_memory().unwrap();
        apply_schema(&conn).unwrap();
        insert(&conn, &rec(1, "Miles Davis", "Kind of Blue", Some(1959), vec!["Jazz"])).unwrap();
        insert(&conn, &rec(2, "Daft Punk", "Random Access Memories", Some(2013), vec!["Electronic"])).unwrap();
        insert(&conn, &rec(3, "Nina Simone", "I Put a Spell on You", Some(1965), vec!["Jazz", "Soul"])).unwrap();
        conn
    }

    #[test]
    fn list_search_is_case_insensitive() {
        let conn = setup();
        let r = list(&conn, &VinylFilters { search: Some("daft".into()), ..Default::default() }).unwrap();
        assert_eq!(r.len(), 1);
        assert_eq!(r[0].artist, "Daft Punk");
    }

    #[test]
    fn list_decade_filter() {
        let conn = setup();
        let r = list(&conn, &VinylFilters { decade: Some(1960), ..Default::default() }).unwrap();
        assert_eq!(r.len(), 1);
        assert_eq!(r[0].title, "I Put a Spell on You");
    }

    #[test]
    fn list_genre_filter_matches_exact_genre() {
        let conn = setup();
        // "Jazz" ne doit pas matcher un genre contenant "Jazz" en sous-chaîne
        let r = list(&conn, &VinylFilters { genre: Some("Jazz".into()), ..Default::default() }).unwrap();
        assert_eq!(r.len(), 2);
        let r = list(&conn, &VinylFilters { genre: Some("Soul".into()), ..Default::default() }).unwrap();
        assert_eq!(r.len(), 1);
    }

    #[test]
    fn list_sort_by_artist_and_year() {
        let conn = setup();
        let r = list(&conn, &VinylFilters { sort: Some(SortKey::Artist), ..Default::default() }).unwrap();
        assert_eq!(r[0].artist, "Daft Punk");
        let r = list(&conn, &VinylFilters { sort: Some(SortKey::Year), ..Default::default() }).unwrap();
        assert_eq!(r[0].year, Some(1959));
    }

    #[test]
    fn update_partial_and_clear_with_empty_string() {
        let conn = setup();
        let v = update(&conn, 1, &VinylUpdate { condition: Some("VG+".into()), notes: Some("Acheté à Lyon".into()), ..Default::default() }).unwrap().unwrap();
        assert_eq!(v.condition.as_deref(), Some("VG+"));
        assert_eq!(v.artist, "Miles Davis"); // inchangé
        let v = update(&conn, 1, &VinylUpdate { notes: Some(String::new()), ..Default::default() }).unwrap().unwrap();
        assert_eq!(v.notes, None); // chaîne vide => NULL
    }

    #[test]
    fn delete_removes_row() {
        let conn = setup();
        assert!(delete(&conn, 2).unwrap());
        assert!(get(&conn, 2).unwrap().is_none());
        assert!(!delete(&conn, 2).unwrap());
    }
}
