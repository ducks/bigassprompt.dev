use super::{Invalid, Result};
use serde::Deserialize;
use std::collections::HashMap;
use toml::Spanned;

#[derive(Deserialize)]
struct Version {
    version: Spanned<i64>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    #[serde(rename = "version")]
    _version: i64,
    pub project: Fields,
    pub skills: Vec<Source>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Fields {
    pub name: Spanned<String>,
    pub description: Option<Spanned<String>>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Source {
    pub id: Spanned<String>,
    pub path: Spanned<String>,
}

pub fn parse(file: &str, text: &str) -> Result<Manifest> {
    let line = |offset| text[..offset].bytes().filter(|&b| b == b'\n').count() + 1;
    let diagnostic = |e: toml::de::Error| {
        let offset = e.span().map_or(0, |s| s.start);
        let col = text[..offset].rsplit('\n').next().unwrap().chars().count() + 1;
        Invalid(format!("{file}:{}:{col}: {}", line(offset), e.message()))
    };
    let version = toml::from_str::<Version>(text).map_err(diagnostic)?.version;
    if *version.get_ref() != 1 {
        return Err(Invalid(format!(
            "{file}:{}: unsupported version {}, expected 1",
            line(version.span().start),
            version.get_ref()
        )));
    }
    let manifest: Manifest = toml::from_str(text).map_err(diagnostic)?;
    for (key, field) in [
        ("name", Some(&manifest.project.name)),
        ("description", manifest.project.description.as_ref()),
    ] {
        if let Some(field) = field {
            let value = field.get_ref();
            if value.is_empty()
                || value.trim() != value
                || value.contains(char::is_control)
                || value.contains(['\u{2028}', '\u{2029}'])
            {
                return Err(Invalid(format!(
                    "{file}:{}: project.{key} must be nonblank, single-line and trimmed",
                    line(field.span().start)
                )));
            }
        }
    }
    if manifest.skills.is_empty() {
        return Err(Invalid(format!("{file}: declare at least one skill")));
    }
    let mut ids = HashMap::new();
    let mut errors = Vec::new();
    for source in &manifest.skills {
        let id = source.id.get_ref();
        let n = line(source.id.span().start);
        if !id.split('-').all(|part| {
            !part.is_empty()
                && part
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
        }) {
            errors.push(format!("{file}:{n}: invalid skill ID {id:?}, use lowercase letters or digits separated by single hyphens"));
        } else if let Some(first) = ids.get(id) {
            errors.push(format!(
                "{file}:{n}: duplicate skill ID '{id}' (first declared at line {first})"
            ));
        } else {
            ids.insert(id, n);
        }
        let path = source.path.get_ref();
        let relative = path.trim_start_matches("./");
        if relative.trim().is_empty()
            || relative.starts_with(['/', '~', '@'])
            || relative.contains(['\\', ':'])
            || relative.contains(char::is_control)
            || relative.split('/').any(|p| p == "..")
        {
            errors.push(format!(
                "{file}:{}: skill {id:?}: invalid relative path {path:?}",
                line(source.path.span().start)
            ));
        }
    }
    if errors.is_empty() {
        Ok(manifest)
    } else {
        Err(Invalid(errors.join("\n")))
    }
}
