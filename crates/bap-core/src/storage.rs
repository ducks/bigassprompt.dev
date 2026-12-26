use super::{Error, Invalid, MARKER, OUTPUT, Result, project::metadata};
use std::{
    fs,
    io::{self, Write},
    path::Path,
};
use tempfile::NamedTempFile;

#[derive(Debug)]
pub enum Status {
    Created,
    Updated,
    Unchanged,
}

pub fn persist(root: &Path, bytes: &[u8], check: bool) -> Result<Status> {
    if !root.is_absolute() {
        return Err(Invalid("expected absolute output root".into()));
    }
    let dest = root.join(OUTPUT);
    let context = |e: io::Error| Invalid(format!("{OUTPUT}: {e}"));
    let status = match metadata(&dest).map_err(context)? {
        None if check => return Err(Error::Missing),
        None => Status::Created,
        Some(m) if !m.is_file() => {
            return Err(Invalid(format!(
                "{OUTPUT}: expected regular file, no symlinks"
            )));
        }
        Some(_) => {
            let previous = fs::read(&dest).map_err(context)?;
            if previous == bytes {
                return Ok(Status::Unchanged);
            }
            if check {
                return Err(Error::Stale);
            }
            if previous.split(|&b| b == b'\n').next() != Some(MARKER.as_bytes()) {
                return Err(Invalid(format!(
                    "{OUTPUT}: refusing to replace unmarked file. Move it or use bap build --stdout."
                )));
            }
            Status::Updated
        }
    };
    let mut temp = NamedTempFile::new_in(root).map_err(context)?;
    temp.write_all(bytes).map_err(context)?;
    if matches!(status, Status::Created) {
        temp.persist_noclobber(dest)
    } else {
        temp.persist(dest)
    }
    .map_err(|e| context(e.error))?;
    Ok(status)
}

const START: &str = r#"version = 1

[project]
name = "my-project"

[[skills]]
id = "foundation"
path = "skills/foundation"
"#;
const GUIDE: &str =
    "Run the test suite before reporting a change.\nDescribe any checks you could not run.\n";

pub fn init(root: &Path) -> Result<()> {
    if !root.is_absolute() {
        return Err(Invalid("expected absolute init directory".into()));
    }
    let dirs = ["skills", "skills/foundation"];
    let files = [("bap.toml", START), ("skills/foundation/SKILL.md", GUIDE)];
    let context = |name: &str, e: io::Error| Invalid(format!("{name}: {e}"));
    for name in dirs {
        if metadata(&root.join(name))
            .map_err(|e| context(name, e))?
            .is_some_and(|m| !m.is_dir())
        {
            return Err(Invalid(format!("{name}: expected directory, no symlinks")));
        }
    }
    for (name, _) in files {
        if metadata(&root.join(name))
            .map_err(|e| context(name, e))?
            .is_some()
        {
            return Err(Invalid(format!("{name}: already exists")));
        }
    }
    let mut created_files = Vec::new();
    let mut created_dirs = Vec::new();
    let result = (|| {
        for name in dirs {
            let path = root.join(name);
            if metadata(&path).map_err(|e| context(name, e))?.is_none() {
                fs::create_dir(&path).map_err(|e| context(name, e))?;
                created_dirs.push(path);
            }
        }
        for (name, text) in files {
            let path = root.join(name);
            let mut file = fs::File::create_new(&path).map_err(|e| context(name, e))?;
            created_files.push(path);
            file.write_all(text.as_bytes())
                .map_err(|e| context(name, e))?;
        }
        Ok(())
    })();
    if result.is_err() {
        for file in created_files {
            let _ = fs::remove_file(file);
        }
        for dir in created_dirs.into_iter().rev() {
            let _ = fs::remove_dir(dir);
        }
    }
    result
}
