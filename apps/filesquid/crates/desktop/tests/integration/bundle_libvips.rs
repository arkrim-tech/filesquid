//! Integration tests for `scripts/bundle-libvips.sh` (Task DE-F3.1; ADR 006, ADR 011, ADR 035):
//! the script that copies libvips and the libraries it links into a staging `Frameworks`
//! folder for the macOS app bundle, rewrites their load paths to the bundle, signs them ad hoc
//! and writes the Tauri overlay that puts them in the app. It runs only on macOS; these tests
//! drive it on any Unix with stand-in `otool`, `install_name_tool` and `codesign` programs
//! first on `PATH`, over stand-in library files whose load commands are given in side files.
#![cfg(unix)]

use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicU32, Ordering};

/// Distinguishes the scratch directories of one test process.
static SCRATCH: AtomicU32 = AtomicU32::new(0);

/// A stand-in `otool`: `-L` prints the file's own install name (`<file>.id`) and the names
/// in `<file>.deps`, `-D` the install name, `-l` one `LC_RPATH` per line of `<file>.rpaths`.
const OTOOL: &str = r#"#!/bin/sh
mode="$1"; file="$2"
[ -f "$file" ] || { echo "otool: $file: no such file" >&2; exit 1; }
case "$mode" in
  -L)
    echo "$file:"
    if [ -f "$file.id" ]; then printf '\t%s (compatibility version 1.0.0, current version 1.0.0)\n' "$(cat "$file.id")"; fi
    if [ -f "$file.deps" ]; then
      while IFS= read -r dep; do printf '\t%s (compatibility version 1.0.0, current version 1.0.0)\n' "$dep"; done < "$file.deps"
    fi ;;
  -D)
    echo "$file:"
    if [ -f "$file.id" ]; then cat "$file.id"; fi ;;
  -l)
    if [ -f "$file.rpaths" ]; then
      while IFS= read -r r; do printf 'Load command 9\n          cmd LC_RPATH\n      cmdsize 32\n         path %s (offset 12)\n' "$r"; done < "$file.rpaths"
    fi ;;
esac
"#;

/// A stand-in that appends its name and arguments, one call per line, to `$CALLS`.
const RECORDER: &str = "#!/bin/sh\nprintf '%s' \"$(basename \"$0\")\" >> \"$CALLS\"\nfor a in \"$@\"; do printf ' %s' \"$a\" >> \"$CALLS\"; done\necho >> \"$CALLS\"\n";

/// Syntax Bash 3.2, the Bash macOS ships, lacks or mishandles: array expansion (an empty
/// array under `set -u` fails, so the scripts use no arrays), associative arrays,
/// `declare -g`, namerefs, mapfile/readarray, case-changing expansions, `|&`, the `;&` and
/// `;;&` case terminators, `wait -n` and `[[ -v`.
const BASH_4_SYNTAX: [&str; 14] = [
    "[@]",
    "[*]",
    "declare -A",
    "declare -g",
    "local -n",
    "mapfile",
    "readarray",
    ",,}",
    "^^}",
    "|&",
    ";&",
    ";;&",
    "wait -n",
    "[[ -v",
];

/// The bundling script in the crate.
fn script() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("scripts/bundle-libvips.sh")
}

/// A scratch directory with a stand-in Homebrew prefix, removed when dropped.
struct Prefix(PathBuf);

impl Prefix {
    /// Make a scratch directory with the stand-in tools in `tools/`. Performs filesystem I/O.
    fn new(label: &str) -> Self {
        init_logging();
        let n = SCRATCH.fetch_add(1, Ordering::Relaxed);
        let name = format!("de-f3.1-bundle-{label}-{}-{n}", std::process::id());
        let dir = std::env::temp_dir().join(name);
        std::fs::create_dir_all(dir.join("tools")).expect("tools folder");
        let prefix = Self(dir);
        prefix.tool("otool", OTOOL);
        prefix.tool("install_name_tool", RECORDER);
        prefix.tool("codesign", RECORDER);
        prefix
    }

    /// Write the executable stand-in `name`. Performs filesystem I/O.
    fn tool(&self, name: &str, body: &str) {
        let path = self.0.join("tools").join(name);
        std::fs::write(&path, body).expect("stand-in tool");
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).expect("mode");
    }

    /// Write the stand-in library `lib/<leaf>` with install name `<prefix>/lib/<leaf>`, the
    /// load commands `deps` and the run paths `rpaths`; return its path. Performs I/O.
    fn library(&self, leaf: &str, deps: &[&str], rpaths: &[&str]) -> PathBuf {
        let path = self.0.join("lib").join(leaf);
        std::fs::create_dir_all(path.parent().expect("parent")).expect("lib folder");
        std::fs::write(&path, b"stand-in dylib").expect("library");
        let side = |ext: &str, lines: &[&str]| {
            let text: String = lines.iter().map(|l| format!("{l}\n")).collect();
            std::fs::write(format!("{}.{ext}", path.display()), text).expect("side file");
        };
        side("id", &[&path.display().to_string()]);
        side("deps", deps);
        side("rpaths", rpaths);
        path
    }

    /// The absolute name of `lib/<leaf>` in this prefix.
    fn lib(&self, leaf: &str) -> String {
        self.0.join("lib").join(leaf).display().to_string()
    }

    /// A Homebrew-like libvips: libvips links GLib by absolute path, GObject through its run
    /// path, and a macOS system library; GLib links libintl and a system library.
    fn homebrew_vips(&self, extra: &[&str]) -> PathBuf {
        let glib = self.lib("libglib-2.0.0.dylib");
        self.library("libintl.8.dylib", &["/usr/lib/libSystem.B.dylib"], &[]);
        self.library(
            "libglib-2.0.0.dylib",
            &[&self.lib("libintl.8.dylib"), "/usr/lib/libiconv.2.dylib"],
            &[],
        );
        self.library("libgobject-2.0.0.dylib", &[&glib], &[]);
        let mut deps = vec![
            glib.as_str(),
            "@rpath/libgobject-2.0.0.dylib",
            "/usr/lib/libSystem.B.dylib",
        ];
        deps.extend_from_slice(extra);
        self.library("libvips.42.dylib", &deps, &["@loader_path"])
    }

    /// Run the script with `arguments`, the stand-in tools first on `PATH` and `tmp` as its
    /// temporary folder. Starts a process.
    fn run_in(&self, tmp: &Path, arguments: &[&str]) -> Output {
        let path = format!(
            "{}:{}",
            self.0.join("tools").display(),
            std::env::var("PATH").unwrap_or_default()
        );
        Command::new("bash")
            .arg(script())
            .args(arguments)
            .env("PATH", path)
            .env("CALLS", self.0.join("calls.txt"))
            .env("TMPDIR", tmp)
            .output()
            .expect("the bundling script starts")
    }

    /// Run the script with `arguments`, the stand-in tools first on `PATH`. Starts a process.
    fn run(&self, arguments: &[&str]) -> Output {
        let path = format!(
            "{}:{}",
            self.0.join("tools").display(),
            std::env::var("PATH").unwrap_or_default()
        );
        Command::new("bash")
            .arg(script())
            .args(arguments)
            .env("PATH", path)
            .env("CALLS", self.0.join("calls.txt"))
            .output()
            .expect("the bundling script starts")
    }

    /// The calls the stand-in tools recorded, one per line. Reads a file.
    fn calls(&self) -> Vec<String> {
        std::fs::read_to_string(self.0.join("calls.txt"))
            .unwrap_or_default()
            .lines()
            .map(String::from)
            .collect()
    }
}

impl Drop for Prefix {
    fn drop(&mut self) {
        if let Err(err) = std::fs::remove_dir_all(&self.0) {
            tracing::warn!(error = %err, "scratch directory not removed");
        }
    }
}

/// Install the JSON stdout subscriber of the logging rule for this test binary once, so a
/// cleanup warning is emitted as a structured event.
fn init_logging() {
    let installed = tracing_subscriber::fmt()
        .json()
        .with_writer(std::io::stdout)
        .try_init();
    // `try_init` fails only when a subscriber is already installed, by an earlier test of
    // this binary; that one writes to stdout too, so the failure is recorded and not acted on.
    if let Err(error) = installed {
        tracing::debug!(%error, "the JSON stdout subscriber is already installed");
    }
}

/// The names in `<out>/Frameworks`, sorted. Reads a folder.
fn staged(out: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(out.join("Frameworks"))
        .map(|entries| {
            entries
                .filter_map(Result::ok)
                .map(|e| e.file_name().to_string_lossy().into_owned())
                .collect()
        })
        .unwrap_or_default();
    names.sort();
    names
}

/// The text of a run's standard error.
fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

#[test]
fn it_stages_libvips_and_every_library_it_links_except_the_system_ones() {
    let prefix = Prefix::new("stage");
    let vips = prefix.homebrew_vips(&[]);
    let out = prefix.0.join("out");
    let output = prefix.run(&[
        "--library",
        &vips.display().to_string(),
        "--out",
        &out.display().to_string(),
    ]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(
        staged(&out),
        vec![
            "libglib-2.0.0.dylib",
            "libgobject-2.0.0.dylib",
            "libintl.8.dylib",
            "libvips.42.dylib"
        ]
    );
}

#[test]
fn it_points_every_staged_library_at_the_bundle() {
    let prefix = Prefix::new("rewrite");
    let vips = prefix.homebrew_vips(&[]);
    let out = prefix.0.join("out");
    let output = prefix.run(&[
        "--library",
        &vips.display().to_string(),
        "--out",
        &out.display().to_string(),
    ]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let calls = prefix.calls();
    let expected = [
        "install_name_tool -id @executable_path/../Frameworks/libvips.42.dylib ".to_string(),
        format!(
            "install_name_tool -change {} @executable_path/../Frameworks/libglib-2.0.0.dylib ",
            prefix.lib("libglib-2.0.0.dylib")
        ),
        "install_name_tool -change @rpath/libgobject-2.0.0.dylib \
         @executable_path/../Frameworks/libgobject-2.0.0.dylib "
            .to_string(),
    ];
    for call in &expected {
        let found = calls
            .iter()
            .any(|c| c.starts_with(call.as_str()) && c.ends_with("/Frameworks/libvips.42.dylib"));
        assert!(found, "missing {call}\n{calls:#?}");
    }
    assert!(
        !calls.iter().any(|c| c.contains("/usr/lib/")),
        "a system library was rewritten: {calls:#?}"
    );
}

#[test]
fn it_signs_every_staged_library_ad_hoc_after_rewriting_it() {
    let prefix = Prefix::new("sign");
    let vips = prefix.homebrew_vips(&[]);
    let out = prefix.0.join("out");
    let output = prefix.run(&[
        "--library",
        &vips.display().to_string(),
        "--out",
        &out.display().to_string(),
    ]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let calls = prefix.calls();
    let leaves = staged(&out);
    assert_eq!(leaves.len(), 4, "{leaves:?}");
    for leaf in leaves {
        let ends = format!("/Frameworks/{leaf}");
        let sign_at = calls
            .iter()
            .position(|c| c.starts_with("codesign --force --sign - ") && c.ends_with(&ends))
            .unwrap_or_else(|| panic!("{leaf} not signed: {calls:#?}"));
        let last_rewrite = calls
            .iter()
            .rposition(|c| c.starts_with("install_name_tool") && c.ends_with(&ends))
            .unwrap_or_else(|| panic!("{leaf} never rewritten: {calls:#?}"));
        assert!(
            sign_at > last_rewrite,
            "{leaf} signed before its last rewrite"
        );
    }
}

#[test]
fn it_writes_the_overlay_that_puts_the_staged_libraries_in_the_app() {
    let prefix = Prefix::new("overlay");
    let vips = prefix.homebrew_vips(&[]);
    let out = prefix.0.join("out");
    let output = prefix.run(&[
        "--library",
        &vips.display().to_string(),
        "--out",
        &out.display().to_string(),
    ]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let text = std::fs::read_to_string(out.join("tauri.bundle.libvips.json")).expect("overlay");
    let overlay: serde_json::Value = serde_json::from_str(&text).expect("overlay JSON");
    let files = overlay
        .pointer("/bundle/macOS/files")
        .and_then(serde_json::Value::as_object)
        .expect("bundle.macOS.files");
    assert_eq!(files.len(), 4, "{text}");
    let canonical_out = std::fs::canonicalize(&out).expect("canonical out");
    for leaf in staged(&out) {
        let source = canonical_out
            .join("Frameworks")
            .join(&leaf)
            .display()
            .to_string();
        let key = format!("Frameworks/{leaf}");
        assert_eq!(
            files.get(&key).and_then(|v| v.as_str()),
            Some(source.as_str()),
            "{text}"
        );
    }
}

#[test]
fn it_refuses_a_libvips_that_links_imagemagick() {
    let prefix = Prefix::new("magick");
    let magick = prefix.lib("libMagickCore-7.Q16HDRI.10.dylib");
    prefix.library("libMagickCore-7.Q16HDRI.10.dylib", &[], &[]);
    let vips = prefix.homebrew_vips(&[&magick]);
    let out = prefix.0.join("out");
    let output = prefix.run(&[
        "--library",
        &vips.display().to_string(),
        "--out",
        &out.display().to_string(),
    ]);
    assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
    assert!(
        stderr(&output).contains("ImageMagick"),
        "{}",
        stderr(&output)
    );
    assert!(!out.join("tauri.bundle.libvips.json").exists());
}

#[test]
fn it_refuses_a_linked_library_it_cannot_find() {
    let prefix = Prefix::new("missing");
    let vips = prefix.homebrew_vips(&["/nonexistent/libgone.1.dylib"]);
    let out = prefix.0.join("out");
    let output = prefix.run(&[
        "--library",
        &vips.display().to_string(),
        "--out",
        &out.display().to_string(),
    ]);
    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert!(
        stderr(&output).contains("/nonexistent/libgone.1.dylib"),
        "{}",
        stderr(&output)
    );
    assert!(!out.join("tauri.bundle.libvips.json").exists());
}

#[test]
fn it_refuses_a_library_that_does_not_exist() {
    let prefix = Prefix::new("no-library");
    let out = prefix.0.join("out");
    let output = prefix.run(&[
        "--library",
        "/nonexistent/libvips.42.dylib",
        "--out",
        &out.display().to_string(),
    ]);
    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert!(!out.exists());
}

#[test]
fn it_refuses_two_libraries_with_one_file_name() {
    let prefix = Prefix::new("collision");
    let other = prefix.0.join("other/lib/libintl.8.dylib");
    std::fs::create_dir_all(other.parent().expect("parent")).expect("folder");
    std::fs::write(&other, b"another libintl").expect("library");
    std::fs::write(
        format!("{}.id", other.display()),
        format!("{}\n", other.display()),
    )
    .expect("id");
    let other_name = other.display().to_string();
    let vips = prefix.homebrew_vips(&[&other_name]);
    let out = prefix.0.join("out");
    let output = prefix.run(&[
        "--library",
        &vips.display().to_string(),
        "--out",
        &out.display().to_string(),
    ]);
    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert!(
        stderr(&output).contains("libintl.8.dylib"),
        "{}",
        stderr(&output)
    );
}

#[test]
fn it_follows_a_library_reached_under_two_names_to_its_one_copy() {
    let prefix = Prefix::new("two-names");
    let vips = prefix.homebrew_vips(&[]);
    let alias = prefix.0.join("lib/libintl.dylib");
    std::os::unix::fs::symlink(prefix.0.join("lib/libintl.8.dylib"), &alias).expect("alias");
    let alias_name = alias.display().to_string();
    let gobject_deps = format!("{}\n{alias_name}\n", prefix.lib("libglib-2.0.0.dylib"));
    std::fs::write(
        format!("{}.deps", prefix.lib("libgobject-2.0.0.dylib")),
        gobject_deps,
    )
    .expect("deps");
    let out = prefix.0.join("out");
    let output = prefix.run(&[
        "--library",
        &vips.display().to_string(),
        "--out",
        &out.display().to_string(),
    ]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(staged(&out).len(), 4, "{:?}", staged(&out));
    let rewrite = format!(
        "install_name_tool -change {alias_name} @executable_path/../Frameworks/libintl.8.dylib "
    );
    let calls = prefix.calls();
    let found = calls
        .iter()
        .any(|c| c.starts_with(&rewrite) && c.ends_with("/libgobject-2.0.0.dylib"));
    assert!(
        found,
        "the alias does not point at the one staged copy: {calls:#?}"
    );
}

#[test]
fn it_leaves_out_a_system_library_reached_through_a_run_path() {
    let prefix = Prefix::new("system-rpath");
    let system = std::fs::read_dir("/usr/lib")
        .expect("/usr/lib")
        .filter_map(Result::ok)
        .map(|e| e.path())
        .find(|p| p.is_file())
        .expect("a file in /usr/lib");
    let name = format!(
        "@rpath/{}",
        system.file_name().expect("name").to_string_lossy()
    );
    let vips = prefix.homebrew_vips(&[&name]);
    std::fs::write(
        format!("{}.rpaths", vips.display()),
        "@loader_path\n/usr/lib\n",
    )
    .expect("rpaths");
    let out = prefix.0.join("out");
    let output = prefix.run(&[
        "--library",
        &vips.display().to_string(),
        "--out",
        &out.display().to_string(),
    ]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(staged(&out).len(), 4, "{:?}", staged(&out));
}

#[test]
fn it_leaves_nothing_behind_when_a_step_fails() {
    let prefix = Prefix::new("no-partial");
    let vips = prefix.homebrew_vips(&[]);
    prefix.tool(
        "codesign",
        "#!/bin/sh\necho 'codesign: refused' >&2\nexit 1\n",
    );
    let tmp = prefix.0.join("tmp");
    std::fs::create_dir_all(&tmp).expect("temporary folder");
    let out = prefix.0.join("out");
    let output = prefix.run_in(
        &tmp,
        &[
            "--library",
            &vips.display().to_string(),
            "--out",
            &out.display().to_string(),
        ],
    );
    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert!(
        !out.exists(),
        "a partial staging folder was left at {}",
        out.display()
    );
    let left: Vec<_> = std::fs::read_dir(&tmp)
        .expect("temporary folder")
        .filter_map(Result::ok)
        .map(|e| e.file_name())
        .collect();
    assert!(
        left.is_empty(),
        "the private staging folder was left: {left:?}"
    );
}

#[test]
fn it_publishes_into_an_empty_folder_reached_through_a_symbolic_link() {
    let prefix = Prefix::new("linked-out");
    let vips = prefix.homebrew_vips(&[]);
    let real = prefix.0.join("volume/staging");
    std::fs::create_dir_all(&real).expect("empty folder");
    let out = prefix.0.join("out");
    std::os::unix::fs::symlink(&real, &out).expect("link");
    let output = prefix.run(&[
        "--library",
        &vips.display().to_string(),
        "--out",
        &out.display().to_string(),
    ]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(staged(&out).len(), 4, "{:?}", staged(&out));
    assert!(real.join("tauri.bundle.libvips.json").is_file());
}

#[test]
fn it_uses_no_shell_feature_newer_than_the_bash_macos_ships() {
    let text = std::fs::read_to_string(script()).expect("script");
    for feature in BASH_4_SYNTAX {
        assert!(!text.contains(feature), "bundle-libvips.sh uses {feature}");
    }
}
