//! Version 1 stores a wrapped per-file key and authenticated, encrypted JSON records.
use argon2::{Algorithm, Argon2, Params, Version};
use chacha20poly1305::{
    XChaCha20Poly1305, XNonce,
    aead::{Aead, KeyInit, Payload},
};
use rusqlite::{Connection, OpenFlags, params};
use serde::{Deserialize, Serialize};
use std::{io::ErrorKind, path::Path};
use tempfile::NamedTempFile;
use zeroize::{ZeroizeOnDrop, Zeroizing};

type Result<T> = std::result::Result<T, String>;
type Key = Zeroizing<[u8; 32]>;
const APP_ID: u32 = 0x4b425831; // KBX1
const HEADER: &str = "CREATE TABLE keybox (id INTEGER PRIMARY KEY CHECK(id=1), salt BLOB NOT NULL, wrapped_key BLOB NOT NULL) STRICT";
const RECORDS: &str = "CREATE TABLE records (id TEXT PRIMARY KEY, revision INTEGER NOT NULL, content BLOB NOT NULL) STRICT";
const INVALID: &str = "文件格式无效或已损坏，请选择 KeyBox 创建的密码库。";
const DAMAGED: &str = "记录校验失败，密码库可能已损坏。";
const CHANGED: &str = "记录已发生变化，请重新打开密码库后再试。";
const KEY_CONTEXT: &[u8] = b"KeyBox/v1/data-key";

#[derive(Serialize, Deserialize, ZeroizeOnDrop)]
pub struct Fields {
    pub name: String,
    pub username: String,
    pub email: String,
    pub password: String,
}

#[derive(Serialize)]
pub struct Summary {
    pub id: String,
    pub revision: i64,
    pub name: String,
    pub username: String,
    pub email: String,
}

impl Fields {
    fn summary(&self, id: String, revision: i64) -> Summary {
        Summary {
            id,
            revision,
            name: self.name.clone(),
            username: self.username.clone(),
            email: self.email.clone(),
        }
    }
}

pub struct Vault {
    db: Connection,
    salt: Vec<u8>,
    key: Key,
}

fn sql_error(error: rusqlite::Error) -> String {
    format!("数据库操作失败：{error}")
}

fn random<const N: usize>() -> Result<[u8; N]> {
    let mut bytes = [0; N];
    getrandom::getrandom(&mut bytes).map_err(|_| "无法获取系统随机数。")?;
    Ok(bytes)
}

// These parameters and the associated-data format are part of the v1 file format.
fn wrapping_key(password: &str, salt: &[u8]) -> Result<Key> {
    if password.is_empty() {
        return Err("请输入主密码。".into());
    }
    let mut key = Key::default();
    let params = Params::new(65536, 3, 1, Some(32)).map_err(|_| "密钥参数无效。")?;
    Argon2::new(Algorithm::Argon2id, Version::V0x13, params)
        .hash_password_into(password.as_bytes(), salt, key.as_mut())
        .map_err(|_| "生成密钥失败。")?;
    Ok(key)
}

// Each box consists of the random 24-byte nonce followed by the ciphertext and tag.
fn seal(key: &Key, data: &[u8], context: &[u8]) -> Result<Vec<u8>> {
    let nonce = random::<24>()?;
    let cipher = XChaCha20Poly1305::new((&**key).into());
    let mut output = nonce.to_vec();
    let ciphertext = cipher
        .encrypt(
            XNonce::from_slice(&nonce),
            Payload {
                msg: data,
                aad: context,
            },
        )
        .map_err(|_| "加密失败。")?;
    output.extend(ciphertext);
    Ok(output)
}

fn unseal(key: &Key, data: &[u8], context: &[u8]) -> Result<Zeroizing<Vec<u8>>> {
    if data.len() < 40 {
        return Err(DAMAGED.into());
    }
    XChaCha20Poly1305::new((&**key).into())
        .decrypt(
            XNonce::from_slice(&data[..24]),
            Payload {
                msg: &data[24..],
                aad: context,
            },
        )
        .map(Zeroizing::new)
        .map_err(|_| DAMAGED.into())
}

fn connect(path: &Path, writable: bool) -> Result<Connection> {
    let flags = if writable {
        OpenFlags::SQLITE_OPEN_READ_WRITE
    } else {
        OpenFlags::SQLITE_OPEN_READ_ONLY
    };
    let db = Connection::open_with_flags(path, flags)
        .map_err(|_| "无法打开文件，请检查路径与读写权限。")?;
    db.pragma_update(None, "trusted_schema", false)
        .map_err(sql_error)?;
    Ok(db)
}

struct Header {
    salt: Vec<u8>,
    wrapped_key: Vec<u8>,
}

fn read_header(db: &Connection) -> Result<Header> {
    let invalid = |_: rusqlite::Error| INVALID.to_owned();
    let app_id: u32 = db
        .query_row("PRAGMA application_id", [], |r| r.get(0))
        .map_err(invalid)?;
    if app_id != APP_ID {
        return Err(INVALID.into());
    }
    let version: i64 = db
        .query_row("PRAGMA user_version", [], |r| r.get(0))
        .map_err(invalid)?;
    if version != 1 {
        return Err("此版本的 KeyBox 不支持该密码库格式。".into());
    }
    let mut statement = db
        .prepare("SELECT sql FROM sqlite_schema WHERE name NOT GLOB 'sqlite_*' ORDER BY name")
        .map_err(invalid)?;
    let schema = statement
        .query_map([], |r| r.get::<_, String>(0))
        .map_err(invalid)?
        .collect::<rusqlite::Result<Vec<_>>>()
        .map_err(invalid)?;
    if schema != [HEADER, RECORDS] {
        return Err(INVALID.into());
    }
    db.query_row("SELECT salt, wrapped_key FROM keybox WHERE id=1 AND length(salt)=16 AND length(wrapped_key)=72", [], |r| {
        Ok(Header { salt: r.get(0)?, wrapped_key: r.get(1)? })
    }).map_err(invalid)
}

pub fn inspect(path: &Path) -> Result<()> {
    read_header(&connect(path, false)?).map(|_| ())
}

impl Vault {
    pub fn create(path: &Path, password: &str) -> Result<Self> {
        let salt = random::<16>()?;
        let master = wrapping_key(password, &salt)?;
        let key = Key::new(random()?);
        let wrapped = seal(&master, key.as_ref(), KEY_CONTEXT)?;
        let temp = NamedTempFile::new_in(path.parent().ok_or("请选择保存位置。")?)
            .map_err(|_| "无法在该目录创建文件。")?;
        {
            let mut db = connect(temp.path(), true)?;
            let tx = db.transaction().map_err(sql_error)?;
            tx.pragma_update(None, "application_id", APP_ID)
                .map_err(sql_error)?;
            tx.pragma_update(None, "user_version", 1)
                .map_err(sql_error)?;
            tx.execute_batch(&format!("{HEADER}; {RECORDS};"))
                .map_err(sql_error)?;
            tx.execute(
                "INSERT INTO keybox VALUES (1, ?1, ?2)",
                params![salt, wrapped],
            )
            .map_err(sql_error)?;
            tx.commit().map_err(sql_error)?;
        }
        temp.persist_noclobber(path)
            .map_err(|e| match e.error.kind() {
                ErrorKind::AlreadyExists => "文件已存在，请选择新的文件名。",
                _ => "无法保存密码库，请检查目录权限。",
            })?;
        let db = connect(path, true)?;
        let header = read_header(&db)?;
        if header.wrapped_key != wrapped {
            return Err("目标文件已发生变化。".into());
        }
        Ok(Self {
            db,
            salt: header.salt,
            key,
        })
    }

    pub fn open(path: &Path, password: &str) -> Result<Self> {
        let db = connect(path, true)?;
        let header = read_header(&db)?;
        let master = wrapping_key(password, &header.salt)?;
        let raw = unseal(&master, &header.wrapped_key, KEY_CONTEXT)
            .map_err(|_| "主密码不正确，或数据库密钥已损坏。")?;
        let mut key = Key::default();
        key.copy_from_slice(&raw);
        Ok(Self {
            db,
            salt: header.salt,
            key,
        })
    }

    // Re-wrap the unchanged data key under a new master password. Records stay untouched.
    pub fn change_password(&mut self, current: &str, new: &str) -> Result<()> {
        if current.is_empty() {
            return Err("请输入原主密码。".into());
        }
        if new.is_empty() {
            return Err("请输入新主密码。".into());
        }
        let master = wrapping_key(current, &self.salt)?;
        let wrapped: Vec<u8> = self
            .db
            .query_row("SELECT wrapped_key FROM keybox WHERE id=1", [], |r| {
                r.get(0)
            })
            .map_err(sql_error)?;
        let raw = unseal(&master, &wrapped, KEY_CONTEXT)
            .map_err(|_| "原主密码不正确，或数据库密钥已损坏。".to_owned())?;
        if raw.as_slice() != &self.key[..] {
            return Err(DAMAGED.into());
        }

        let salt = random::<16>()?;
        let new_master = wrapping_key(new, &salt)?;
        let new_wrapped = seal(&new_master, self.key.as_ref(), KEY_CONTEXT)?;
        let tx = self.db.transaction().map_err(sql_error)?;
        let count = tx
            .execute(
                "UPDATE keybox SET salt=?1, wrapped_key=?2 WHERE id=1",
                params![salt, new_wrapped],
            )
            .map_err(sql_error)?;
        if count != 1 {
            return Err("更新主密码失败，请重新打开密码库后再试。".into());
        }
        tx.commit().map_err(sql_error)?;
        self.salt = salt.to_vec();
        Ok(())
    }

    fn decode(&self, id: &str, revision: i64, blob: &[u8]) -> Result<Fields> {
        let raw = unseal(
            &self.key,
            blob,
            format!("record/{id}/{revision}").as_bytes(),
        )?;
        serde_json::from_slice(&raw).map_err(|_| DAMAGED.into())
    }

    pub fn list(&self) -> Result<Vec<Summary>> {
        let mut stmt = self
            .db
            .prepare("SELECT id, revision, content FROM records ORDER BY rowid DESC")
            .map_err(sql_error)?;
        let mut rows = stmt.query([]).map_err(sql_error)?;
        let mut items = Vec::new();
        while let Some(row) = rows.next().map_err(sql_error)? {
            let id: String = row.get(0).map_err(sql_error)?;
            let revision = row.get(1).map_err(sql_error)?;
            let blob: Vec<u8> = row.get(2).map_err(sql_error)?;
            items.push(self.decode(&id, revision, &blob)?.summary(id, revision));
        }
        Ok(items)
    }

    pub fn password(&self, id: &str, revision: i64) -> Result<String> {
        let blob: Vec<u8> = self
            .db
            .query_row(
                "SELECT content FROM records WHERE id=?1 AND revision=?2",
                params![id, revision],
                |r| r.get(0),
            )
            .map_err(|_| CHANGED)?;
        Ok(self.decode(id, revision, &blob)?.password.clone())
    }

    pub fn save(&self, fields: Fields, target: Option<(String, i64)>) -> Result<Summary> {
        if fields.password.is_empty() {
            return Err("请填写记录密码。".into());
        }
        let editing = target.is_some();
        let (id, previous) = match target {
            Some(target) => target,
            None => (format!("{:032x}", u128::from_be_bytes(random()?)), 0),
        };
        let revision = previous.checked_add(1).ok_or(CHANGED)?;
        let raw = Zeroizing::new(serde_json::to_vec(&fields).map_err(|_| "无法保存记录。")?);
        let blob = seal(
            &self.key,
            &raw,
            format!("record/{id}/{revision}").as_bytes(),
        )?;
        if editing {
            let count = self
                .db
                .execute(
                    "UPDATE records SET revision=?1, content=?2 WHERE id=?3 AND revision=?4",
                    params![revision, blob, id, previous],
                )
                .map_err(sql_error)?;
            if count == 0 {
                return Err(CHANGED.into());
            }
        } else {
            self.db
                .execute(
                    "INSERT INTO records VALUES (?1,?2,?3)",
                    params![id, revision, blob],
                )
                .map_err(sql_error)?;
        }
        Ok(fields.summary(id, revision))
    }

    pub fn delete(&self, id: &str, revision: i64) -> Result<()> {
        let count = self
            .db
            .execute(
                "DELETE FROM records WHERE id=?1 AND revision=?2",
                params![id, revision],
            )
            .map_err(sql_error)?;
        if count == 0 {
            return Err(CHANGED.into());
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fields(password: &str) -> Fields {
        Fields {
            name: "Example account".into(),
            email: "user@example.test".into(),
            username: "sample-user".into(),
            password: password.into(),
        }
    }

    #[test]
    fn round_trip_and_integrity() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("vault.sqlite");
        let master = "master password";
        let vault = Vault::create(&path, master).unwrap();
        assert!(vault.save(fields(""), None).is_err());
        let item = vault.save(fields("original secret"), None).unwrap();
        drop(vault);
        let bytes = std::fs::read(&path).unwrap();
        for secret in [
            master,
            "original secret",
            "user@example.test",
            "sample-user",
            "Example account",
        ] {
            assert!(!bytes.windows(secret.len()).any(|w| w == secret.as_bytes()));
        }
        assert!(inspect(&path).is_ok());
        assert!(Vault::open(&path, "incorrect").is_err());
        assert!(Vault::create(&path, "other").is_err());
        let vault = Vault::open(&path, master).unwrap();
        assert_eq!(vault.list().unwrap()[0].name, "Example account");
        assert_eq!(vault.password(&item.id, 1).unwrap(), "original secret");
        vault
            .save(fields("new secret"), Some((item.id.clone(), 1)))
            .unwrap();
        assert!(vault.delete(&item.id, 1).is_err());
        assert_eq!(vault.password(&item.id, 2).unwrap(), "new secret");
        let other = vault.save(fields("second secret"), None).unwrap();
        vault
            .db
            .execute(
                "UPDATE records SET content=(SELECT content FROM records WHERE id=?1) WHERE id=?2",
                params![item.id, other.id],
            )
            .unwrap();
        assert!(vault.list().is_err());
        vault.delete(&other.id, 1).unwrap();
        vault.delete(&item.id, 2).unwrap();
        drop(vault);
        assert!(
            Vault::open(&path, master)
                .unwrap()
                .list()
                .unwrap()
                .is_empty()
        );
    }

    #[test]
    fn change_master_password_keeps_records() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("change.db");
        let mut vault = Vault::create(&path, "old master").unwrap();
        let item = vault.save(fields("secret value"), None).unwrap();

        assert!(vault.change_password("", "new master").is_err());
        assert!(vault.change_password("wrong", "new master").is_err());
        assert!(vault.change_password("old master", "").is_err());
        assert!(Vault::open(&path, "old master").is_ok());

        vault.change_password("old master", "new master").unwrap();
        assert!(Vault::open(&path, "old master").is_err());
        let reopened = Vault::open(&path, "new master").unwrap();
        assert_eq!(reopened.password(&item.id, 1).unwrap(), "secret value");
        assert_eq!(reopened.list().unwrap().len(), 1);
        let bytes = std::fs::read(&path).unwrap();
        for secret in ["new master", "secret value"] {
            assert!(!bytes.windows(secret.len()).any(|w| w == secret.as_bytes()));
        }
    }

    #[test]
    fn rejects_foreign_changed_and_missing_files() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("test.db");
        assert!(inspect(&path).is_err());
        assert!(!path.exists());
        std::fs::write(&path, b"invalid").unwrap();
        assert!(inspect(&path).is_err());
        let path = dir.path().join("foreign.db");
        let db = Connection::open(&path).unwrap();
        db.execute("CREATE TABLE unrelated(id)", []).unwrap();
        assert!(inspect(&path).is_err());
        let path = dir.path().join("vault.db");
        let vault = Vault::create(&path, "master").unwrap();
        vault
            .db
            .execute("ALTER TABLE records ADD COLUMN extra TEXT", [])
            .unwrap();
        assert!(inspect(&path).is_err());
    }
}
