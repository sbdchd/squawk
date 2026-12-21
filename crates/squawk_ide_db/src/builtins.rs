#[cfg(not(target_arch = "wasm32"))]
use std::hash::{Hash, Hasher};
#[cfg(not(target_arch = "wasm32"))]
use std::path::PathBuf;

#[cfg(not(target_arch = "wasm32"))]
use etcetera::BaseStrategy;
use squawk_sema::builtins::BUILTINS_SQL;
#[cfg(not(target_arch = "wasm32"))]
use squawk_sema::extensions::BundledExtension;
use squawk_sema::file::FileId;
#[cfg(not(target_arch = "wasm32"))]
use url::Url;

#[cfg(not(target_arch = "wasm32"))]
use crate::ExtensionFile;
use crate::{Db, File};

#[salsa::tracked]
pub fn builtins_file(db: &dyn Db) -> File {
    File::new(db, BUILTINS_SQL.into(), FileId::Builtins)
}

#[cfg(not(target_arch = "wasm32"))]
#[salsa::tracked]
pub fn builtins_url(db: &dyn Db) -> Option<Url> {
    let builtins = builtins_file(db);
    stub_url("builtins.sql", builtins.content(db))
}

#[cfg(not(target_arch = "wasm32"))]
pub fn extension_url(db: &dyn Db, extension: BundledExtension) -> Option<Url> {
    extension_stub_url(db, ExtensionFile::new(db, extension))
}

#[cfg(not(target_arch = "wasm32"))]
#[salsa::tracked]
fn extension_stub_url(db: &dyn Db, file: ExtensionFile) -> Option<Url> {
    let extension = file.extension(db);
    stub_url(extension.path(), extension.sql())
}

#[cfg(not(target_arch = "wasm32"))]
pub fn is_stub_url(uri: &Url) -> bool {
    let Ok(path) = uri.to_file_path() else {
        return false;
    };
    let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
        return false;
    };
    let sql = if name == "builtins.sql" {
        BUILTINS_SQL
    } else if let Some(extension) = BundledExtension::from_path(name) {
        extension.sql()
    } else {
        return false;
    };
    stub_path(name, sql).as_deref() == Some(path.as_path())
}

#[cfg(not(target_arch = "wasm32"))]
fn stub_path(name: &str, sql: &str) -> Option<PathBuf> {
    let mut hasher = rustc_hash::FxHasher::default();
    sql.hash(&mut hasher);
    let key = format!("{:016x}", hasher.finish());

    let strategy = etcetera::base_strategy::choose_base_strategy().ok()?;
    Some(
        strategy
            .cache_dir()
            .join("squawk/stubs")
            .join(key)
            .join(name),
    )
}

#[cfg(not(target_arch = "wasm32"))]
fn stub_url(name: &str, sql: &str) -> Option<Url> {
    let path = stub_path(name, sql)?;
    if !path.is_file() {
        let dir = path.parent()?;
        std::fs::create_dir_all(dir).ok()?;
        let tmp = dir.join(format!("{name}.{}.tmp", std::process::id()));
        std::fs::write(&tmp, sql).ok()?;
        if std::fs::rename(&tmp, &path).is_err() {
            let _ = std::fs::remove_file(&tmp);
            if !path.is_file() {
                return None;
            }
        }
    }
    Url::from_file_path(path).ok()
}
