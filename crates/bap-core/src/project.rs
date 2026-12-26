use super::{Document, Invalid, OUTPUT, Result, manifest, normalize};
use std::{
    collections::HashMap,
    fs, io,
    path::{Path, PathBuf},
};

pub struct Project {
    pub root: PathBuf,
    pub name: String,
    pub description: Option<String>,
    pub skills: Vec<Document>,
}

pub(crate) fn metadata(path: &Path) -> io::Result<Option<fs::Metadata>> {
    match fs::symlink_metadata(path) {
        Ok(m) => Ok(Some(m)),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e),
    }
}

fn regular_component(path: &Path) -> io::Result<fs::Metadata> {
    let m = fs::symlink_metadata(path)?;
    if m.is_symlink() {
        return Err(io::Error::other("symlinks are forbidden"));
    }
    Ok(m)
}

// Device and inode identify hard links without opening the destination.
#[cfg(unix)]
type Identity = (u64, u64);
#[cfg(unix)]
fn identity(_: &Path, meta: &fs::Metadata) -> io::Result<Identity> {
    use std::os::unix::fs::MetadataExt;
    Ok((meta.dev(), meta.ino()))
}

#[cfg(not(unix))]
type Identity = same_file::Handle;
#[cfg(not(unix))]
fn identity(path: &Path, _: &fs::Metadata) -> io::Result<Identity> {
    Identity::from_path(path)
}

fn source(
    root: &Path,
    raw: &str,
    id: &str,
    output_key: Option<&Identity>,
    seen: &mut HashMap<Identity, String>,
) -> io::Result<Document> {
    let mut path = root.to_owned();
    for part in Path::new(raw).components() {
        path.push(part);
        regular_component(&path)?;
    }
    if regular_component(&path)?.is_dir() {
        // Check the spelling even on case-insensitive filesystems.
        if !fs::read_dir(&path)?.any(|entry| entry.is_ok_and(|e| e.file_name() == "SKILL.md")) {
            return Err(io::Error::other("directory requires SKILL.md"));
        }
        path.push("SKILL.md");
    }
    let portable = path
        .strip_prefix(root)
        .map_err(io::Error::other)?
        .to_string_lossy()
        .replace('\\', "/");
    let meta =
        regular_component(&path).map_err(|e| io::Error::other(format!("{portable}: {e}")))?;
    if !meta.is_file() || !portable.ends_with(".md") {
        return Err(io::Error::other(
            "expected a regular .md file or a directory containing SKILL.md",
        ));
    }
    let canonical = path.canonicalize()?;
    if !canonical.starts_with(root) {
        return Err(io::Error::other("outside project root"));
    }
    let key = identity(&path, &meta)?;
    if output_key == Some(&key) {
        return Err(io::Error::other("output cannot be a source"));
    }
    if let Some(first) = seen.get(&key) {
        return Err(io::Error::other(format!(
            "duplicate source, also declared by '{first}'"
        )));
    }
    seen.insert(key, id.into());
    let (body, start_line) =
        normalize(&fs::read(path)?).map_err(|e| io::Error::other(format!("{portable}: {e}")))?;
    Ok(Document {
        id: id.into(),
        path: portable,
        body,
        start_line,
    })
}

pub fn load(path: &Path) -> Result<Project> {
    let file = path.to_string_lossy().replace('\\', "/");
    if !path.is_absolute() {
        return Err(Invalid("expected absolute manifest argument".into()));
    }
    let context = |e: io::Error| Invalid(format!("{file}: {e}"));
    if !regular_component(path).map_err(context)?.is_file() {
        return Err(Invalid(format!("{file}: expected regular manifest")));
    }
    let root = path.parent().unwrap().canonicalize().map_err(context)?;
    let manifest = manifest::parse(&file, &fs::read_to_string(path).map_err(context)?)?;
    let output = root.join(OUTPUT);
    let output_key = metadata(&output)
        .and_then(|m| {
            m.filter(fs::Metadata::is_file)
                .map(|m| identity(&output, &m))
                .transpose()
        })
        .map_err(|e| Invalid(format!("{OUTPUT}: {e}")))?;
    let mut seen = HashMap::new();
    let mut skills = Vec::new();
    let mut errors = Vec::new();
    for entry in manifest.skills {
        let id = entry.id.into_inner();
        let raw = entry.path.into_inner();
        match source(&root, &raw, &id, output_key.as_ref(), &mut seen) {
            Ok(doc) => skills.push(doc),
            Err(e) => errors.push(format!(
                "skill '{id}' at {}: {e}",
                raw.trim_start_matches("./")
            )),
        }
    }
    if !errors.is_empty() {
        return Err(Invalid(errors.join("\n")));
    }
    Ok(Project {
        root,
        name: manifest.project.name.into_inner(),
        description: manifest.project.description.map(|v| v.into_inner()),
        skills,
    })
}
