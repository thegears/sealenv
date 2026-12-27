use color_eyre::eyre::Result;
use rusqlite::{Connection, params};

use crate::crypto;

use std::path::PathBuf;

pub fn get_db_path() -> Result<PathBuf> {
    let mut path = dirs::data_local_dir()
        .ok_or_else(|| color_eyre::eyre::eyre!("Could not find local data directory."))?;
    path.push("sealenv");
    std::fs::create_dir_all(&path)?;
    path.push("sealenv.db");
    Ok(path)
}

pub fn init_db() -> Result<Connection> {
    let path = get_db_path()?;
    let conn = Connection::open(path)?;
    conn.execute(
        "CREATE TABLE IF NOT EXISTS secrets (
            project TEXT NOT NULL,
            key TEXT NOT NULL,
            value BLOB NOT NULL,
            nonce BLOB NOT NULL,
            PRIMARY KEY (project, key)
        )",
        [],
    )?;
    Ok(conn)
}

pub fn set_secret(
    conn: &Connection,
    project: &str,
    key: &str,
    value: &[u8],
    nonce: &[u8; 12],
) -> Result<()> {
    conn.execute(
        "INSERT OR REPLACE INTO secrets (project, key, value, nonce) VALUES (?1, ?2, ?3, ?4)",
        params![project, key, value, nonce.as_slice()],
    )?;
    Ok(())
}

pub fn get_secret(conn: &Connection, project: &str, key: &str) -> Result<(Vec<u8>, [u8; 12])> {
    let (value, nonce_vec): (Vec<u8>, Vec<u8>) = conn.query_row(
        "SELECT value, nonce FROM secrets WHERE project = ?1 AND key = ?2",
        params![project, key],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )?;

    let nonce: [u8; 12] = nonce_vec
        .try_into()
        .map_err(|_| color_eyre::eyre::eyre!("Geçersiz nonce boyutu"))?;

    Ok((value, nonce))
}

pub fn get_all_secrets(
    conn: &Connection,
    project: &str,
) -> Result<Vec<(String, Vec<u8>, [u8; 12])>> {
    let mut stmt = conn.prepare(
        "SELECT key, value, nonce FROM secrets WHERE project = ?1 AND key != '__verify__'",
    )?;

    let rows = stmt.query_map(params![project], |row| {
        let key: String = row.get(0)?;
        let value: Vec<u8> = row.get(1)?;
        let nonce_vec: Vec<u8> = row.get(2)?;
        let nonce: [u8; 12] = nonce_vec.try_into().map_err(|_| {
            rusqlite::Error::InvalidColumnType(2, "nonce".to_string(), rusqlite::types::Type::Blob)
        })?;
        Ok((key, value, nonce))
    })?;

    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

pub fn has_verify_key(conn: &Connection, project: &str) -> Result<bool> {
    let exists: bool = conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM secrets WHERE project = ?1 AND key = '__verify__')",
        params![project],
        |row| row.get(0),
    )?;
    Ok(exists)
}

pub fn verify_master_key(conn: &Connection, project: &str, master_key: &[u8; 32]) -> Result<()> {
    let (ct, nonce) = get_secret(conn, project, "__verify__")?;
    let decrypted = crypto::decrypt(&ct, &nonce, master_key)
        .map_err(|_| color_eyre::eyre::eyre!("Wrong master key!"))?;
    if decrypted != "OK" {
        return Err(color_eyre::eyre::eyre!("Wrong master key!"));
    }
    Ok(())
}
