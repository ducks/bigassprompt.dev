use std::{fs, path::Path, process::Command};
use tempfile::{TempDir, tempdir};

const OUTPUT: &str = "BIGASSPROMPT.md";
const SOURCE: &str = "skills/foundation/SKILL.md";
const GOLD: &str = include_str!("../../../examples/bean-ledger/BIGASSPROMPT.md");
const MANIFEST: &str = include_str!("../../../examples/bean-ledger/bap.toml");
const BEAN: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../examples/bean-ledger");
const CHECK: &[&str] = &["build", "--check"];
const PRINT: &[&str] = &["build", "--stdout"];

fn run(dir: &Path, args: &[&str], code: i32) -> (String, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_bap"))
        .current_dir(dir)
        .args(args)
        .output()
        .unwrap();
    let stdout = String::from_utf8(out.stdout).unwrap();
    let stderr = String::from_utf8(out.stderr).unwrap();
    assert_eq!(out.status.code(), Some(code), "{args:?}: {stderr}");
    if code != 0 {
        assert!(stdout.is_empty());
        assert!(!stderr.is_empty());
    }
    (stdout, stderr)
}
fn put(dir: &Path, path: &str, data: impl AsRef<[u8]>) {
    let file = dir.join(path);
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(file, data).unwrap();
}
fn read(dir: &Path, path: &str) -> String {
    fs::read_to_string(dir.join(path)).unwrap()
}
fn example() -> TempDir {
    let dir = tempdir().unwrap();
    for path in ["bap.toml", SOURCE, "skills/roast-log.md"] {
        put(dir.path(), path, read(Path::new(BEAN), path));
    }
    dir
}

#[test]
fn lifecycle() {
    let tmp = tempdir().unwrap();
    let d = tmp.path();
    run(d, &["validate"], 1);
    run(d, &["init"], 0);
    let originals = [read(d, "bap.toml"), read(d, SOURCE)];
    run(d, &["init"], 1);
    assert_eq!(originals, [read(d, "bap.toml"), read(d, SOURCE)]);
    assert_eq!(
        run(d, &["list"], 0),
        (
            "foundation\tskills/foundation/SKILL.md\n".into(),
            String::new()
        )
    );
    let (out, err) = run(d, &["validate"], 0);
    assert!(out.is_empty() && err.contains("1 skill"));
    let (md, err) = run(d, PRINT, 0);
    assert!(err.is_empty() && md.contains("# my-project\n\n## foundation"));
    assert!(run(d, CHECK, 3).1.contains("missing"));
    let file = d.join(OUTPUT);
    assert!(!file.exists());
    let (out, err) = run(d, &["build"], 0);
    assert!(
        out.is_empty() && err.contains("created") && err.contains(&format!("{} bytes", md.len()))
    );
    assert_eq!(read(d, OUTPUT), md);
    let old = std::time::UNIX_EPOCH + std::time::Duration::from_secs(1000000000);
    fs::File::options()
        .write(true)
        .open(&file)
        .unwrap()
        .set_modified(old)
        .unwrap();
    run(d, CHECK, 0);
    assert!(run(d, &["build"], 0).1.contains("unchanged"));
    assert_eq!(file.metadata().unwrap().modified().unwrap(), old);
    assert_eq!(read(d, OUTPUT), md);
}
#[test]
fn init_collision() {
    let tmp = tempdir().unwrap();
    let d = tmp.path();
    put(d, SOURCE, "mine");
    run(d, &["init"], 1);
    assert!(!d.join("bap.toml").exists());
    assert_eq!(read(d, SOURCE), "mine");
}
#[test]
fn golden_edit_move_reorder() {
    let tmp = example();
    let d = tmp.path();
    assert_eq!(run(d, PRINT, 0).0, GOLD);
    run(d, &["build"], 0);
    put(d, "skills/roast-log.md", "New sentence.");
    assert!(run(d, CHECK, 3).1.contains("stale"));
    assert_eq!(read(d, OUTPUT), GOLD);
    assert!(run(d, &["build"], 0).1.contains("updated"));
    let edited = GOLD.replace(
        "Record green weight and roasted weight in grams.",
        "New sentence.",
    );
    assert_eq!(read(d, OUTPUT), edited);
    fs::rename(d.join("skills/roast-log.md"), d.join("new file.md")).unwrap();
    let moved = MANIFEST.replace("skills/roast-log.md", "./new file.md");
    put(d, "bap.toml", &moved);
    run(d, CHECK, 0);
    let blocks: Vec<_> = moved.split("[[skills]]").collect();
    put(
        d,
        "bap.toml",
        format!(
            "{}[[skills]]{}\n[[skills]]{}",
            blocks[0], blocks[2], blocks[1]
        ),
    );
    let (title, rest) = edited.split_once("## foundation").unwrap();
    let (first, second) = rest.split_once("\n\n## roast-log").unwrap();
    assert_eq!(
        run(d, PRINT, 0).0,
        format!("{title}## roast-log{second}\n## foundation{first}\n")
    );
    assert_eq!(
        run(d, &["list"], 0).0,
        "roast-log\tnew file.md\nfoundation\tskills/foundation/SKILL.md\n"
    );
}
#[test]
fn separate_roots() {
    for _ in 0..2 {
        let tmp = example();
        let d = tmp.path();
        fs::create_dir(d.join("nested dir")).unwrap();
        run(&d.join("nested dir"), &["list"], 1);
        fs::rename(d.join("bap.toml"), d.join("custom.toml")).unwrap();
        run(
            &d.join("nested dir"),
            &["build", "--manifest-path", "../custom.toml"],
            0,
        );
        assert_eq!(read(d, OUTPUT), GOLD);
    }
}
#[test]
fn invalid_manifest() {
    let tmp = example();
    let d = tmp.path();
    for (input, msg) in [
        ("[bad".into(), "bap.toml:1:"),
        ("version=2\nfuture=true".into(), "unsupported version"),
        (
            "version=1\nskills=[]\n[project]\nname='x'".into(),
            "at least one",
        ),
        ("version=1".into(), "missing field"),
        (format!("extra=1\n{MANIFEST}"), "unknown field"),
        (
            MANIFEST.replace("[project]", "[project]\nextra=1"),
            "unknown field",
        ),
        (format!("{MANIFEST}extra=1"), "unknown field"),
        (MANIFEST.replace("bean-ledger", " spaced"), "project.name"),
        (
            MANIFEST.replace("Inventory", "\\nInventory"),
            "project.description",
        ),
        (
            MANIFEST.replace("roast-log\"", "foundation\""),
            "first declared at line 8",
        ),
        (
            MANIFEST.replace("skills/roast-log.md", SOURCE),
            "duplicate source",
        ),
    ] {
        put(d, "bap.toml", input);
        let err = run(d, &["validate"], 1).1;
        assert!(err.contains(msg), "{msg} in {err}");
    }
    for bad in ["", "-x", "A", "a-", "a--b", "a.b", "é"] {
        put(d, "bap.toml", MANIFEST.replace("foundation", bad));
        assert!(run(d, &["validate"], 1).1.contains("invalid skill ID"));
    }
}
#[test]
fn invalid_sources() {
    let tmp = example();
    let d = tmp.path();
    run(d, &["build"], 0);
    for (data, msg) in [
        (b" \t\n".as_slice(), "empty"),
        (b"\xff", "UTF-8"),
        (b"x\0", "NUL"),
        (b"---\nx", "line 1"),
    ] {
        put(d, "skills/roast-log.md", data);
        for args in [PRINT, &["build"], &["list"], CHECK] {
            assert!(run(d, args, 1).1.contains(msg));
        }
        assert_eq!(read(d, OUTPUT), GOLD);
    }
    fs::remove_file(d.join(SOURCE)).unwrap();
    let err = run(d, &["validate"], 1).1;
    assert!(err.find("SKILL.md").unwrap() < err.find("roast-log").unwrap());
}
#[test]
fn literal_markdown() {
    let tmp = example();
    let d = tmp.path();
    let body = "  café  \n\n---\n\n```sh\n$(touch BAD) {{x}}\n```\n<b>🐈</b>";
    put(
        d,
        SOURCE,
        format!(
            "\u{feff}---\r\n!tag\r---\r \t\r{}",
            body.replace('\n', "\r\n")
        ),
    );
    put(d, "skills/foundation/run.sh", "#!/bin/sh\ntouch BAD\n");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(
            d.join("skills/foundation/run.sh"),
            fs::Permissions::from_mode(0o755),
        )
        .unwrap();
    }
    assert_eq!(
        run(d, PRINT, 0).0,
        GOLD.replace("Run the test suite before reporting a change.", body)
    );
    assert!(!d.join("BAD").exists() && !d.join("skills/foundation/BAD").exists());
}
#[test]
fn reject_paths() {
    let tmp = example();
    let d = tmp.path();
    for bad in [
        "../x.md",
        "./../x.md",
        "a/../x.md",
        "/x.md",
        "C:/a.md",
        "a\\\\b.md",
        "//host/a.md",
        "https://x/y.md",
        "git@host:x.md",
        "@org/skill",
        "a\\tb.md",
        "",
    ] {
        put(d, "bap.toml", MANIFEST.replace("skills/roast-log.md", bad));
        assert!(
            run(d, PRINT, 1).1.contains("invalid relative path"),
            "{bad}"
        );
    }
    put(d, OUTPUT, GOLD);
    put(
        d,
        "bap.toml",
        MANIFEST.replace("skills/roast-log.md", OUTPUT),
    );
    assert!(run(d, PRINT, 1).1.contains("output cannot"));
}
#[test]
fn protect_output() {
    let tmp = example();
    let d = tmp.path();
    put(d, OUTPUT, "mine");
    assert!(run(d, CHECK, 3).1.contains("stale"));
    assert!(run(d, &["build"], 1).1.contains("unmarked"));
    assert_eq!(run(d, PRINT, 0).0, GOLD);
    assert_eq!(read(d, OUTPUT), "mine");
    fs::remove_file(d.join(OUTPUT)).unwrap();
    fs::create_dir(d.join(OUTPUT)).unwrap();
    for args in [CHECK, &["build"]] {
        run(d, args, 1);
    }
}
#[cfg(unix)]
#[test]
fn aliases_and_special_files() {
    use std::os::unix::{fs::symlink, net::UnixListener};
    let tmp = example();
    let d = tmp.path();
    let output = d.join(OUTPUT);
    fs::hard_link(d.join(SOURCE), &output).unwrap();
    run(d, PRINT, 1);
    fs::remove_file(&output).unwrap();
    symlink(SOURCE, &output).unwrap();
    run(d, CHECK, 1);
    run(d, &["build"], 1);
    fs::remove_file(&output).unwrap();
    let _socket = UnixListener::bind(&output).unwrap();
    run(d, CHECK, 1);
    run(d, &["build"], 1);
    let src = d.join(SOURCE);
    fs::remove_file(&src).unwrap();
    let _source_socket = UnixListener::bind(&src).unwrap();
    run(d, PRINT, 1);
    fs::remove_file(&src).unwrap();
    symlink("../roast-log.md", &src).unwrap();
    assert!(run(d, PRINT, 1).1.contains("symlink"));
    fs::rename(d.join("skills"), d.join("real")).unwrap();
    symlink("real", d.join("skills")).unwrap();
    run(d, &["list"], 1);
    symlink("bap.toml", d.join("link")).unwrap();
    run(d, &["--manifest-path", "link", "validate"], 1);
    fs::remove_file(d.join("bap.toml")).unwrap();
    run(d, &["init"], 1);
}
#[test]
fn usage() {
    let tmp = tempdir().unwrap();
    let d = tmp.path();
    for args in [
        &["unknown"][..],
        &["build", "--check", "--stdout"],
        &["init", "--manifest-path", "x"],
    ] {
        run(d, args, 2);
    }
    for flag in ["--help", "--version"] {
        assert!(run(d, &[flag], 0).0.contains("bap"));
    }
    for cmd in ["init", "list", "validate", "build"] {
        assert!(run(d, &[cmd, "--help"], 0).0.contains("Example"));
    }
}
