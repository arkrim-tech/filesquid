//! Integration tests for `scripts/linked-inventory.sh` (Task DE-F3.1; ADR 011, ADR 035
//! Decision 5, ADR 006): the script that lists what a desktop build links, for the licence and
//! patent review. They run the script against this test binary and against stand-in library
//! files in a temporary directory, on the platform the tests run on. Unix only: the script is
//! a shell script that reads ELF and Mach-O files.
#![cfg(unix)]

use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicU32, Ordering};

/// Distinguishes the scratch directories of one test process.
static SCRATCH: AtomicU32 = AtomicU32::new(0);

/// The inventory script in the crate.
fn script() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("scripts/linked-inventory.sh")
}

/// Run the script with `arguments` and wait for it. Starts a process.
fn run_inventory(arguments: &[&str]) -> Output {
    Command::new("bash")
        .arg(script())
        .args(arguments)
        .output()
        .expect("the inventory script starts")
}

/// The path of this test binary, a real executable of the platform.
fn this_binary() -> String {
    std::env::current_exe()
        .expect("test binary path")
        .to_string_lossy()
        .into_owned()
}

/// The standard output of a run, as text.
fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

/// A scratch directory removed when dropped.
struct Scratch(PathBuf);

impl Scratch {
    /// Make an empty scratch directory named for `label`. Performs filesystem I/O.
    fn new(label: &str) -> Self {
        init_logging();
        let n = SCRATCH.fetch_add(1, Ordering::Relaxed);
        let name = format!("de-f3.1-inventory-{label}-{}-{n}", std::process::id());
        let dir = std::env::temp_dir().join(name);
        std::fs::create_dir_all(&dir).expect("scratch directory");
        let dir = std::fs::canonicalize(&dir).expect("canonical scratch directory");
        Self(dir)
    }

    /// Copy this test binary, a real object file of the platform, to `relative` as a stand-in
    /// library and return its path. Performs filesystem I/O.
    fn object(&self, relative: &str) -> String {
        let path = self.0.join(relative);
        std::fs::create_dir_all(path.parent().expect("parent")).expect("stand-in directory");
        std::fs::copy(this_binary(), &path).expect("copy a real object file");
        path.to_string_lossy().into_owned()
    }

    /// Write the executable stand-in program `tools/<name>` running `body`. Performs I/O.
    fn tool(&self, name: &str, body: &str) {
        use std::os::unix::fs::PermissionsExt as _;
        let tools = self.0.join("tools");
        std::fs::create_dir_all(&tools).expect("tools folder");
        let tool = tools.join(name);
        std::fs::write(&tool, format!("#!/bin/sh\n{body}\n")).expect("stand-in program");
        std::fs::set_permissions(&tool, std::fs::Permissions::from_mode(0o755))
            .expect("executable");
    }

    /// Write a stand-in Mach-O file at `relative` (its first four bytes are a 64-bit Mach-O
    /// magic number) with side files for [`OTOOL`]: its install name `id`, load commands
    /// `deps` and run paths `rpaths`. Returns its path. Performs filesystem I/O.
    fn mach_o(&self, relative: &str, id: Option<&str>, deps: &[&str], rpaths: &[&str]) -> String {
        let path = self.0.join(relative);
        std::fs::create_dir_all(path.parent().expect("parent")).expect("stand-in directory");
        std::fs::write(&path, [0xcf, 0xfa, 0xed, 0xfe, b'm', b'a', b'c', b'h']).expect("mach-o");
        let side = |ext: &str, lines: &[&str]| {
            let text: String = lines.iter().map(|l| format!("{l}\n")).collect();
            std::fs::write(format!("{}.{ext}", path.display()), text).expect("side file");
        };
        side("id", id.as_slice());
        side("deps", deps);
        side("rpaths", rpaths);
        path.to_string_lossy().into_owned()
    }

    /// Write a stand-in file that is not an object file at `relative` and return its path.
    /// Performs filesystem I/O.
    fn stand_in(&self, relative: &str) -> String {
        let path = self.0.join(relative);
        std::fs::create_dir_all(path.parent().expect("parent")).expect("stand-in directory");
        std::fs::write(&path, b"stand-in").expect("stand-in file");
        path.to_string_lossy().into_owned()
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        if let Err(err) = std::fs::remove_dir_all(&self.0) {
            tracing::warn!(error = %err, "scratch directory not removed");
        }
    }
}

/// Install the JSON stdout subscriber of the logging rule for this test binary once, so a
/// cleanup warning is emitted as a structured event. Later calls do nothing.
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

/// The rows of `text` whose first tab-separated field is `kind`.
fn rows<'a>(text: &'a str, kind: &str) -> Vec<&'a str> {
    text.lines()
        .filter(|line| line.split('\t').next() == Some(kind))
        .collect()
}

#[test]
fn it_lists_the_dynamic_libraries_of_a_real_binary() {
    let output = run_inventory(&["--without-vips", "--no-crates", &this_binary()]);
    let text = stdout(&output);
    assert_eq!(output.status.code(), Some(0), "{text}");
    assert_eq!(rows(&text, "file").len(), 1, "{text}");
    let libraries = rows(&text, "lib");
    let libc = if cfg!(target_os = "macos") {
        "libSystem"
    } else {
        "libc.so"
    };
    assert!(libraries.iter().any(|row| row.contains(libc)), "{text}");
    assert!(
        libraries.iter().all(|row| row.starts_with("lib\tlink\t")),
        "{text}"
    );
    assert_eq!(rows(&text, "finding"), vec!["finding\tnone\t-"], "{text}");
}

#[test]
fn it_refuses_a_subject_that_does_not_exist() {
    let output = run_inventory(&["--without-vips", "/nonexistent/FileSquid.app"]);
    assert_eq!(output.status.code(), Some(1));
    let message = String::from_utf8_lossy(&output.stderr);
    assert!(message.contains("subject not found"), "{message}");
}

#[test]
fn it_refuses_a_folder_with_no_executable_in_it() {
    let scratch = Scratch::new("empty");
    scratch.stand_in("Contents/Resources/readme.txt");
    let folder = scratch.0.to_string_lossy().into_owned();
    let output = run_inventory(&["--without-vips", "--no-crates", &folder]);
    assert_eq!(output.status.code(), Some(1));
}

#[test]
fn it_lists_the_run_time_loaded_libvips_and_its_loader_modules() {
    let scratch = Scratch::new("vips");
    let library = scratch.object("lib/libvips.so.42");
    scratch.object("lib/vips-modules-8.15/vips-heif.so");
    scratch.object("lib/vips-modules-8.15/vips-jxl.so");
    let output = run_inventory(&["--no-crates", "--runtime-lib", &library, &this_binary()]);
    let text = stdout(&output);
    assert_eq!(output.status.code(), Some(0), "{text}");
    let modules = rows(&text, "module");
    assert_eq!(modules.len(), 2, "{text}");
    assert!(modules[0].ends_with("vips-heif.so"), "{text}");
    let runtime: Vec<_> = rows(&text, "lib")
        .into_iter()
        .filter(|row| row.starts_with("lib\truntime\t"))
        .collect();
    assert_eq!(runtime.len(), 3, "{text}");
    assert!(
        rows(&text, "vips")[0].starts_with("vips\tlibrary\t"),
        "{text}"
    );
}

#[test]
fn it_fails_when_imagemagick_is_in_the_inventory() {
    let scratch = Scratch::new("magick");
    let library = scratch.object("lib/libvips.so.42");
    scratch.object("lib/vips-modules-8.15/vips-magick.so");
    let output = run_inventory(&["--no-crates", "--runtime-lib", &library, &this_binary()]);
    let text = stdout(&output);
    assert_eq!(output.status.code(), Some(2), "{text}");
    let findings = rows(&text, "finding");
    assert_eq!(findings.len(), 1, "{text}");
    assert!(findings[0].starts_with("finding\timagemagick\t"), "{text}");
    assert!(findings[0].ends_with("vips-magick.so"), "{text}");
}

#[test]
fn it_reports_a_run_time_library_reached_through_a_symbolic_link_loop_as_missing() {
    let scratch = Scratch::new("loop");
    let first = scratch.0.join("libvips.so.42");
    let second = scratch.0.join("libvips.so.42.17");
    std::os::unix::fs::symlink(&second, &first).expect("first link");
    std::os::unix::fs::symlink(&first, &second).expect("second link");
    let library = first.to_string_lossy().into_owned();
    let output = run_inventory(&["--no-crates", "--runtime-lib", &library, &this_binary()]);
    let text = stdout(&output);
    assert_eq!(output.status.code(), Some(1), "{text}");
    let findings = rows(&text, "finding");
    assert_eq!(findings.len(), 1, "{text}");
    assert!(
        findings[0].starts_with("finding\truntime-missing\t"),
        "{text}"
    );
    assert!(rows(&text, "vips").is_empty(), "{text}");
}

#[test]
fn it_reports_a_run_time_library_that_does_not_exist() {
    let output = run_inventory(&[
        "--no-crates",
        "--runtime-lib",
        "/nonexistent/libvips.so.42",
        &this_binary(),
    ]);
    let text = stdout(&output);
    assert_eq!(output.status.code(), Some(1), "{text}");
    let findings = rows(&text, "finding");
    assert_eq!(
        findings,
        vec!["finding\truntime-missing\t/nonexistent/libvips.so.42"],
        "{text}"
    );
}

#[test]
fn it_reports_a_library_it_cannot_inspect() {
    let scratch = Scratch::new("not-an-object");
    let library = scratch.stand_in("lib/libvips.so.42");
    let output = run_inventory(&["--no-crates", "--runtime-lib", &library, &this_binary()]);
    let text = stdout(&output);
    assert_eq!(output.status.code(), Some(1), "{text}");
    let findings = rows(&text, "finding");
    assert_eq!(findings.len(), 1, "{text}");
    assert!(findings[0].starts_with("finding\tuninspected\t"), "{text}");
    assert!(findings[0].ends_with("libvips.so.42"), "{text}");
}

#[test]
fn it_finds_the_app_executable_inside_a_mounted_volume() {
    let scratch = Scratch::new("volume");
    scratch.object("FileSquid.app/Contents/Frameworks/aaa-first.so");
    scratch.object("FileSquid.app/Contents/MacOS/filesquid-desktop");
    let volume = scratch.0.to_string_lossy().into_owned();
    let output = run_inventory(&["--without-vips", "--no-crates", &volume]);
    let text = stdout(&output);
    assert_eq!(output.status.code(), Some(0), "{text}");
    let main = text
        .lines()
        .find(|line| line.starts_with("# main executable: "))
        .unwrap_or_else(|| panic!("no main executable line: {text}"));
    assert_eq!(
        main,
        "# main executable: FileSquid.app/Contents/MacOS/filesquid-desktop"
    );
}

#[test]
fn it_fails_when_imagemagick_is_bundled_inside_the_subject() {
    let scratch = Scratch::new("bundled-magick");
    let executable = scratch.0.join("Contents/MacOS/filesquid-desktop");
    let bundled = scratch.0.join("Contents/Frameworks/libMagickCore-7.so");
    for target in [&executable, &bundled] {
        std::fs::create_dir_all(target.parent().expect("parent")).expect("bundle folder");
        std::fs::copy(this_binary(), target).expect("copy a real object file");
    }
    let folder = scratch.0.to_string_lossy().into_owned();
    let output = run_inventory(&["--without-vips", "--no-crates", &folder]);
    let text = stdout(&output);
    assert_eq!(output.status.code(), Some(2), "{text}");
    let findings = rows(&text, "finding");
    assert_eq!(findings.len(), 1, "{text}");
    assert!(findings[0].starts_with("finding\timagemagick\t"), "{text}");
    assert!(findings[0].ends_with("libMagickCore-7.so"), "{text}");
}

/// Build, with the workspace's `rustc`, the shared library `libfilesquid_absent.so` in
/// `library_dir` and an executable in `dir` that links it, with `library_dir` as its run
/// path. Returns the executable's and the library's paths. Starts processes and performs
/// filesystem I/O.
#[cfg(target_os = "linux")]
fn build_executable_linking_a_library(dir: &Path, library_dir: &Path) -> (String, PathBuf) {
    let library_source = dir.join("absent.rs");
    let program_source = dir.join("program.rs");
    std::fs::write(
        &library_source,
        "#[no_mangle]\npub extern \"C\" fn absent() {}\n",
    )
    .expect("library source");
    std::fs::write(
        &program_source,
        "extern \"C\" { fn absent(); }\nfn main() { unsafe { absent() } }\n",
    )
    .expect("program source");
    std::fs::create_dir_all(library_dir).expect("library folder");
    let library = library_dir.join("libfilesquid_absent.so");
    let rpath = format!("link-arg=-Wl,-rpath,{}", library_dir.display());
    let program = dir.join("program");
    let rustc = |arguments: Vec<&std::ffi::OsStr>| {
        let status = Command::new("rustc")
            .current_dir(env!("CARGO_MANIFEST_DIR"))
            .args(arguments)
            .status()
            .expect("rustc starts");
        assert!(status.success(), "rustc failed");
    };
    rustc(vec![
        "--crate-type".as_ref(),
        "cdylib".as_ref(),
        "--crate-name".as_ref(),
        "filesquid_absent".as_ref(),
        "-o".as_ref(),
        library.as_os_str(),
        library_source.as_os_str(),
    ]);
    rustc(vec![
        "-C".as_ref(),
        rpath.as_ref(),
        "-L".as_ref(),
        library_dir.as_os_str(),
        "-l".as_ref(),
        "dylib=filesquid_absent".as_ref(),
        "-o".as_ref(),
        program.as_os_str(),
        program_source.as_os_str(),
    ]);
    (program.to_string_lossy().into_owned(), library)
}

#[cfg(target_os = "linux")]
#[test]
fn it_fails_when_a_linked_library_cannot_be_found() {
    let scratch = Scratch::new("unresolved");
    let (program, library) = build_executable_linking_a_library(&scratch.0, &scratch.0);
    std::fs::remove_file(&library).expect("remove the library");
    let output = run_inventory(&["--without-vips", "--no-crates", &program]);
    let text = stdout(&output);
    assert_eq!(output.status.code(), Some(1), "{text}");
    let findings = rows(&text, "finding");
    assert_eq!(findings.len(), 1, "{text}");
    assert!(
        findings[0].starts_with("finding\tunresolved\tlibfilesquid_absent.so"),
        "{text}"
    );
}

#[cfg(target_os = "linux")]
#[test]
fn it_keeps_the_whole_path_of_a_library_in_a_folder_with_spaces() {
    let scratch = Scratch::new("spaces");
    let folder = scratch.0.join("My Libraries");
    let (program, library) = build_executable_linking_a_library(&scratch.0, &folder);
    let output = run_inventory(&["--without-vips", "--no-crates", &program]);
    let text = stdout(&output);
    assert_eq!(output.status.code(), Some(0), "{text}");
    let expected = format!("\t{}", library.display());
    assert!(
        rows(&text, "lib")
            .iter()
            .any(|row| row.ends_with(&expected)),
        "{text}"
    );
}

/// Run the script with `arguments` and a stand-in `readelf` first on `PATH`, which runs
/// `body` as a shell script. Starts a process and performs filesystem I/O.
#[cfg(target_os = "linux")]
fn run_inventory_with_readelf(scratch: &Scratch, body: &str, arguments: &[&str]) -> Output {
    run_inventory_with_tool(scratch, "readelf", body, arguments)
}

/// The full path of program `name` on this process's `PATH`. Reads the filesystem.
fn real_program(name: &str) -> String {
    std::env::var("PATH")
        .unwrap_or_default()
        .split(':')
        .map(|dir| Path::new(dir).join(name))
        .find(|candidate| candidate.is_file())
        .unwrap_or_else(|| panic!("{name} is not on PATH"))
        .to_string_lossy()
        .into_owned()
}

/// Run the script with `arguments` and a stand-in program `name` first on `PATH`, which runs
/// `body` as a shell script. Starts a process and performs filesystem I/O.
fn run_inventory_with_tool(
    scratch: &Scratch,
    name: &str,
    body: &str,
    arguments: &[&str],
) -> Output {
    scratch.tool(name, body);
    run_inventory_in(scratch, &[], arguments)
}

/// Run the script with `arguments`, the stand-in programs of `scratch` (if any) first on
/// `PATH`, and the extra environment `env`. Starts a process.
fn run_inventory_in(scratch: &Scratch, env: &[(&str, &str)], arguments: &[&str]) -> Output {
    let path = format!(
        "{}:{}",
        scratch.0.join("tools").display(),
        std::env::var("PATH").unwrap_or_default()
    );
    let mut command = Command::new("bash");
    command.arg(script()).args(arguments).env("PATH", path);
    for (key, value) in env {
        command.env(key, value);
    }
    command.output().expect("the inventory script starts")
}

#[cfg(target_os = "linux")]
#[test]
fn it_reports_a_resolved_library_path_that_is_not_a_file() {
    let scratch = Scratch::new("vanished");
    let body = "printf ' 0x0000000000000001 (NEEDED)             Shared library: [/nonexistent/libgone.so.1]\\n'";
    let output = run_inventory_with_readelf(
        &scratch,
        body,
        &["--without-vips", "--no-crates", &this_binary()],
    );
    let text = stdout(&output);
    assert_eq!(output.status.code(), Some(1), "{text}");
    let findings = rows(&text, "finding");
    assert_eq!(findings.len(), 1, "{text}");
    assert!(
        findings[0].starts_with("finding\tunresolved\t/nonexistent/libgone.so.1"),
        "{text}"
    );
}

#[cfg(target_os = "linux")]
#[test]
fn it_reports_a_library_whose_inspection_fails() {
    let scratch = Scratch::new("inspection-fails");
    let body = "echo 'readelf: Error: cannot read the file' >&2; exit 2";
    let output = run_inventory_with_readelf(
        &scratch,
        body,
        &["--without-vips", "--no-crates", &this_binary()],
    );
    let text = stdout(&output);
    assert_eq!(output.status.code(), Some(1), "{text}");
    let findings = rows(&text, "finding");
    assert_eq!(findings.len(), 1, "{text}");
    assert!(findings[0].starts_with("finding\tuninspected\t"), "{text}");
    assert!(findings[0].contains("readelf failed"), "{text}");
}

#[cfg(target_os = "linux")]
#[test]
fn it_accepts_a_statically_linked_file_as_having_no_libraries() {
    let scratch = Scratch::new("static");
    let body = "printf '\\nThere is no dynamic section in this file.\\n'";
    let output = run_inventory_with_readelf(
        &scratch,
        body,
        &["--without-vips", "--no-crates", &this_binary()],
    );
    let text = stdout(&output);
    assert_eq!(output.status.code(), Some(0), "{text}");
    assert!(rows(&text, "lib").is_empty(), "{text}");
}

#[test]
fn it_reports_a_folder_it_cannot_enumerate() {
    let scratch = Scratch::new("enumeration");
    let bundle = scratch.0.join("bundle");
    std::fs::create_dir_all(&bundle).expect("bundle folder");
    let executable = bundle.join("Contents/MacOS/filesquid-desktop");
    std::fs::create_dir_all(executable.parent().expect("parent")).expect("bundle folders");
    std::fs::copy(this_binary(), &executable).expect("copy a real object file");
    let body = format!(
        "\"{}\" \"$@\"; echo 'find: cannot read a folder' >&2; exit 1",
        real_program("find")
    );
    let subject = bundle.to_string_lossy().into_owned();
    let output = run_inventory_with_tool(
        &scratch,
        "find",
        &body,
        &["--without-vips", "--no-crates", &subject],
    );
    let text = stdout(&output);
    assert_eq!(output.status.code(), Some(1), "{text}");
    assert_eq!(rows(&text, "file").len(), 1, "{text}");
    let findings = rows(&text, "finding");
    assert!(
        findings
            .iter()
            .any(|row| row.starts_with("finding\tunlisted\t")),
        "{text}"
    );
}

#[test]
fn it_never_runs_text_from_the_subject_path() {
    let scratch = Scratch::new("injection");
    let marker = scratch.0.join("ran");
    let folder = scratch
        .0
        .join(format!("audit#x#;e touch {}; #", marker.display()));
    let executable = folder.join("filesquid-desktop");
    std::fs::create_dir_all(&folder).expect("subject folder");
    std::fs::copy(this_binary(), &executable).expect("copy a real object file");
    let subject = folder.to_string_lossy().into_owned();
    let output = run_inventory(&["--without-vips", "--no-crates", &subject]);
    let text = stdout(&output);
    assert!(
        !marker.exists(),
        "the subject path was run as a command: {text}"
    );
    assert_eq!(
        rows(&text, "file"),
        vec!["file\tfilesquid-desktop"],
        "{text}"
    );
}

#[test]
fn it_never_runs_a_program_from_the_inspected_installation() {
    let scratch = Scratch::new("no-program");
    let library = scratch.object("custom/lib/libvips.so.42.17.1");
    let marker = scratch.0.join("ran");
    let vips = scratch.0.join("custom/bin/vips");
    std::fs::create_dir_all(vips.parent().expect("parent")).expect("bin folder");
    std::fs::write(&vips, format!("#!/bin/sh\ntouch '{}'\n", marker.display())).expect("vips");
    {
        use std::os::unix::fs::PermissionsExt as _;
        std::fs::set_permissions(&vips, std::fs::Permissions::from_mode(0o755)).expect("mode");
    }
    let output = run_inventory(&["--no-crates", "--runtime-lib", &library, &this_binary()]);
    let text = stdout(&output);
    assert_eq!(output.status.code(), Some(0), "{text}");
    assert!(
        !marker.exists(),
        "a program beside the library was run: {text}"
    );
    #[cfg(target_os = "macos")]
    {
        let otool = Command::new("otool")
            .args(["-L", &library])
            .output()
            .expect("otool -L on stand-in");
        let line = String::from_utf8_lossy(&otool.stdout)
            .lines()
            .nth(1)
            .expect("second otool -L line")
            .to_owned();
        let ver = line
            .split("current version ")
            .nth(1)
            .and_then(|rest| rest.split(')').next())
            .expect("current version in otool -L");
        let expected = format!("vips\tversion\t{ver} (current version)");
        assert!(rows(&text, "vips").contains(&expected.as_str()), "{text}");
    }
    #[cfg(not(target_os = "macos"))]
    assert!(
        rows(&text, "vips").contains(&"vips\tversion\t42.17.1 (from the file name)"),
        "{text}"
    );
}

#[test]
fn it_bounds_the_whole_run_and_not_each_walk() {
    let scratch = Scratch::new("bound");
    let plain = stdout(&run_inventory(&[
        "--without-vips",
        "--no-crates",
        &this_binary(),
    ]));
    let walked = 1 + rows(&plain, "lib")
        .iter()
        .filter(|row| {
            row.split('\t')
                .nth(3)
                .is_some_and(|path| std::path::Path::new(path).exists())
        })
        .count();
    let library = scratch.object("custom/lib/libvips.so.42");
    let max = walked.to_string();
    let output = run_inventory_in(
        &scratch,
        &[("FILESQUID_INVENTORY_MAX_ITEMS", &max)],
        &["--no-crates", "--runtime-lib", &library, &this_binary()],
    );
    let text = stdout(&output);
    assert_eq!(output.status.code(), Some(1), "{text}");
    assert!(
        rows(&text, "finding")
            .iter()
            .any(|row| row.starts_with("finding\tlimit\t")),
        "{text}"
    );
}

#[test]
fn it_bounds_the_files_it_lists_in_a_folder() {
    let scratch = Scratch::new("many-files");
    for n in 0..3 {
        scratch.object(&format!("bundle/file-{n}"));
    }
    let folder = scratch.0.join("bundle").to_string_lossy().into_owned();
    let output = run_inventory_in(
        &scratch,
        &[("FILESQUID_INVENTORY_MAX_ITEMS", "2")],
        &["--without-vips", "--no-crates", &folder],
    );
    let text = stdout(&output);
    assert_eq!(output.status.code(), Some(1), "{text}");
    assert_eq!(rows(&text, "file").len(), 2, "{text}");
    assert!(
        rows(&text, "finding")
            .iter()
            .any(|row| row.starts_with("finding\tlimit\t")),
        "{text}"
    );
}

#[test]
fn it_reports_a_file_it_cannot_read() {
    let scratch = Scratch::new("unreadable");
    scratch.object("bundle/Contents/MacOS/filesquid-desktop");
    let hidden = scratch.object("bundle/Contents/Frameworks/libhidden.so");
    let copy = scratch.0.join("linked-inventory.sh");
    std::fs::copy(script(), &copy).expect("copy the script");
    {
        use std::os::unix::fs::PermissionsExt as _;
        std::fs::set_permissions(&hidden, std::fs::Permissions::from_mode(0o000)).expect("mode");
        for dir in [scratch.0.clone(), scratch.0.join("bundle")] {
            std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o755)).expect("mode");
        }
    }
    let folder = scratch.0.join("bundle").to_string_lossy().into_owned();
    let tmp = scratch.0.join("tmp");
    std::fs::create_dir_all(&tmp).expect("temporary folder");
    {
        use std::os::unix::fs::PermissionsExt as _;
        std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(0o1777)).expect("mode");
    }
    let output = run_as_unprivileged(&copy, &tmp, &["--without-vips", "--no-crates", &folder]);
    let text = stdout(&output);
    assert_eq!(output.status.code(), Some(1), "{text}");
    assert!(
        rows(&text, "finding")
            .iter()
            .any(|row| row.starts_with("finding\tuninspected\t") && row.contains("libhidden.so")),
        "{text}"
    );
}

/// Run `script` with `arguments` and the temporary folder `tmp` as a user that cannot read a
/// mode-000 file: this process's user unless it is root, which reads every file, else
/// `nobody` through `setpriv`, which the root-run tests need on Linux. Starts a process.
fn run_as_unprivileged(script: &Path, tmp: &Path, arguments: &[&str]) -> Output {
    let root = std::fs::metadata("/proc/self")
        .map(|m| std::os::unix::fs::MetadataExt::uid(&m) == 0)
        .unwrap_or(false);
    let mut command = if root {
        let mut c = Command::new("setpriv");
        c.args(["--reuid=65534", "--regid=65534", "--clear-groups", "bash"]);
        c
    } else {
        Command::new("bash")
    };
    command.arg(script).args(arguments).env("TMPDIR", tmp);
    command.output().expect("the inventory script starts")
}

#[test]
fn it_counts_every_kind_of_mach_o_file_as_an_object() {
    let scratch = Scratch::new("magic");
    let magics: [[u8; 4]; 8] = [
        [0xcf, 0xfa, 0xed, 0xfe],
        [0xce, 0xfa, 0xed, 0xfe],
        [0xfe, 0xed, 0xfa, 0xcf],
        [0xfe, 0xed, 0xfa, 0xce],
        [0xca, 0xfe, 0xba, 0xbe],
        [0xbe, 0xba, 0xfe, 0xca],
        [0xca, 0xfe, 0xba, 0xbf],
        [0xbf, 0xba, 0xfe, 0xca],
    ];
    for (n, magic) in magics.iter().enumerate() {
        let path = scratch.0.join(format!("bundle/object-{n}"));
        std::fs::create_dir_all(path.parent().expect("parent")).expect("folder");
        std::fs::write(&path, [&magic[..], b"rest"].concat()).expect("object");
    }
    scratch.tool("otool", OTOOL);
    let folder = scratch.0.join("bundle").to_string_lossy().into_owned();
    let output = run_inventory_in(
        &scratch,
        &[("FILESQUID_INVENTORY_PLATFORM", "Darwin")],
        &["--without-vips", "--no-crates", &folder],
    );
    let text = stdout(&output);
    assert_eq!(rows(&text, "file").len(), 8, "{text}");
}

/// A stand-in `otool` for the macOS path, reading side files: `-L` prints the file's install
/// name (`<file>.id`, indented as otool indents load commands) and the names in `<file>.deps`;
/// `-D` prints the install name indented by a tab; `-l` prints one `LC_RPATH` per line of
/// `<file>.rpaths` and fails when `<file>.lfail` exists.
const OTOOL: &str = r#"mode="$1"; file="$2"
[ -f "$file" ] || { echo "otool: $file: no such file" >&2; exit 1; }
case "$mode" in
  -L)
    echo "$file:"
    for side in id deps; do
      if [ -f "$file.$side" ]; then
        while IFS= read -r dep; do printf '\t%s (compatibility version 1.0.0, current version 8.15.1)\n' "$dep"; done < "$file.$side"
      fi
    done ;;
  -D)
    echo "$file:"
    if [ -f "$file.id" ]; then printf '\t%s\n' "$(cat "$file.id")"; fi ;;
  -l)
    if [ -f "$file.lfail" ]; then echo "otool: cannot read load commands" >&2; exit 1; fi
    if [ -f "$file.rpaths" ]; then
      while IFS= read -r r; do printf 'Load command 9\n          cmd LC_RPATH\n      cmdsize 32\n         path %s (offset 12)\n' "$r"; done < "$file.rpaths"
    fi ;;
esac"#;

/// An app bundle under `scratch` whose executable links `@rpath/libfoo.dylib`, found through
/// the executable's run path `@executable_path/../Frameworks`. Returns the app's path.
fn mac_app(scratch: &Scratch) -> String {
    scratch.tool("otool", OTOOL);
    scratch.mach_o(
        "FileSquid.app/Contents/MacOS/filesquid-desktop",
        None,
        &["@rpath/libfoo.dylib", "/usr/lib/libSystem.B.dylib"],
        &["@executable_path/../Frameworks"],
    );
    scratch.mach_o(
        "FileSquid.app/Contents/Frameworks/libfoo.dylib",
        Some("@rpath/libfoo.dylib"),
        &["/usr/lib/libSystem.B.dylib"],
        &[],
    );
    scratch
        .0
        .join("FileSquid.app")
        .to_string_lossy()
        .into_owned()
}

#[test]
fn it_leaves_a_dylibs_own_install_name_out_of_its_dependencies() {
    let scratch = Scratch::new("identity");
    let app = mac_app(&scratch);
    let output = run_inventory_in(
        &scratch,
        &[("FILESQUID_INVENTORY_PLATFORM", "Darwin")],
        &["--without-vips", "--no-crates", &app],
    );
    let text = stdout(&output);
    assert_eq!(output.status.code(), Some(0), "{text}");
    assert_eq!(rows(&text, "finding"), vec!["finding\tnone\t-"], "{text}");
}

#[test]
fn it_reports_a_run_path_listing_that_fails() {
    let scratch = Scratch::new("rpath-fails");
    let app = mac_app(&scratch);
    let exe = scratch
        .0
        .join("FileSquid.app/Contents/MacOS/filesquid-desktop");
    std::fs::write(format!("{}.lfail", exe.display()), b"").expect("lfail");
    let output = run_inventory_in(
        &scratch,
        &[("FILESQUID_INVENTORY_PLATFORM", "Darwin")],
        &["--without-vips", "--no-crates", &app],
    );
    let text = stdout(&output);
    assert_eq!(output.status.code(), Some(1), "{text}");
    assert!(
        rows(&text, "finding")
            .iter()
            .any(|row| row.starts_with("finding\tuninspected\t") && row.contains("otool -l")),
        "{text}"
    );
}

#[test]
fn it_finds_the_libvips_bundled_beside_the_app_executable_in_a_volume() {
    let scratch = Scratch::new("bundled-vips");
    mac_app(&scratch);
    scratch.mach_o(
        "FileSquid.app/Contents/Frameworks/libvips.42.dylib",
        Some("@executable_path/../Frameworks/libvips.42.dylib"),
        &["/usr/lib/libSystem.B.dylib"],
        &[],
    );
    let volume = scratch.0.to_string_lossy().into_owned();
    let output = run_inventory_in(
        &scratch,
        &[("FILESQUID_INVENTORY_PLATFORM", "Darwin")],
        &["--no-crates", &volume],
    );
    let text = stdout(&output);
    let bundled = scratch
        .0
        .join("FileSquid.app/Contents/Frameworks/libvips.42.dylib");
    let expected = format!("vips\tlibrary\t{}", bundled.display());
    assert!(rows(&text, "vips").contains(&expected.as_str()), "{text}");
    assert!(
        rows(&text, "vips").contains(&"vips\tversion\t8.15.1 (current version)"),
        "{text}"
    );
}

#[cfg(target_os = "linux")]
#[test]
fn it_looks_for_libvips_where_the_dynamic_loader_looks_first() {
    let scratch = Scratch::new("ld-library-path");
    let library = scratch.object("preferred/libvips.so.42");
    let folder = scratch.0.join("preferred").to_string_lossy().into_owned();
    let output = run_inventory_in(
        &scratch,
        &[("LD_LIBRARY_PATH", &folder)],
        &["--no-crates", &this_binary()],
    );
    let text = stdout(&output);
    let expected = format!("vips\tlibrary\t{library}");
    assert!(rows(&text, "vips").contains(&expected.as_str()), "{text}");
}

#[test]
fn its_help_shows_the_whole_header() {
    let output = run_inventory(&["--help"]);
    let help = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(0), "{help}");
    assert!(help.contains("Exit status: 0 complete inventory"), "{help}");
    assert!(help.contains("finding  <kind> <detail>"), "{help}");
}

#[test]
fn it_uses_no_shell_feature_newer_than_the_bash_macos_ships() {
    let text = std::fs::read_to_string(script()).expect("script");
    let bash_4_syntax = [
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
    for feature in bash_4_syntax {
        assert!(
            !text.contains(feature),
            "linked-inventory.sh uses {feature}"
        );
    }
}

#[cfg(target_os = "linux")]
#[test]
fn it_resolves_an_elf_library_through_ld_library_path() {
    let scratch = Scratch::new("elf-library-path");
    let library = scratch.object("only-here/libonly-here.so.1");
    let folder = scratch.0.join("only-here").to_string_lossy().into_owned();
    let program = this_binary();
    let body = format!(
        "if [ \"$3\" = '{program}' ]; then printf ' 0x1 (NEEDED) Shared library: [libonly-here.so.1]\\n'; fi"
    );
    scratch.tool("readelf", &body);
    let output = run_inventory_in(
        &scratch,
        &[("LD_LIBRARY_PATH", &folder)],
        &["--without-vips", "--no-crates", &program],
    );
    let text = stdout(&output);
    assert_eq!(output.status.code(), Some(0), "{text}");
    assert!(
        rows(&text, "lib").iter().any(|row| row.ends_with(&library)),
        "{text}"
    );
}

#[test]
fn it_lists_the_crates_of_the_features_the_subject_was_built_with() {
    let crate_named = |text: &str, name: &str| {
        rows(text, "crate")
            .iter()
            .any(|row| row.split('\t').nth(1) == Some(name))
    };
    let plain = stdout(&run_inventory(&["--without-vips", &this_binary()]));
    assert!(plain.contains("# crate features: default"), "{plain}");
    assert!(
        !crate_named(&plain, "tauri-plugin-wdio-webdriver"),
        "{plain}"
    );
    let output = run_inventory(&[
        "--without-vips",
        "--features",
        "test-webdriver",
        &this_binary(),
    ]);
    let text = stdout(&output);
    assert_eq!(output.status.code(), Some(0), "{text}");
    assert!(text.contains("# crate features: test-webdriver"), "{text}");
    assert!(crate_named(&text, "tauri-plugin-wdio-webdriver"), "{text}");
}

#[cfg(target_os = "linux")]
#[test]
fn it_walks_a_bundled_library_from_the_executable_that_loads_it() {
    let scratch = Scratch::new("bundled-chain");
    let frameworks = scratch.0.join("FileSquid.app/Contents/Frameworks");
    let (program, library) = build_executable_linking_a_library(&scratch.0, &frameworks);
    let executable = scratch
        .0
        .join("FileSquid.app/Contents/MacOS/filesquid-desktop");
    std::fs::create_dir_all(executable.parent().expect("parent")).expect("bundle folders");
    std::fs::rename(&program, &executable).expect("move the executable into the bundle");
    let app = scratch
        .0
        .join("FileSquid.app")
        .to_string_lossy()
        .into_owned();
    let output = run_inventory(&["--without-vips", "--no-crates", &app]);
    let text = stdout(&output);
    assert_eq!(output.status.code(), Some(0), "{text}");
    let expected = format!("lib\tlink\tbundled\t{}", library.display());
    assert!(rows(&text, "lib").contains(&expected.as_str()), "{text}");
}

#[test]
fn it_fails_when_the_rust_crates_cannot_be_listed() {
    let scratch = Scratch::new("no-workspace");
    let copy = scratch.0.join("crates/desktop/scripts/linked-inventory.sh");
    std::fs::create_dir_all(copy.parent().expect("parent")).expect("script folder");
    std::fs::copy(script(), &copy).expect("copy the script");
    let output = Command::new("bash")
        .arg(&copy)
        .args(["--without-vips", &this_binary()])
        .output()
        .expect("the copied script starts");
    let text = stdout(&output);
    assert_eq!(output.status.code(), Some(1), "{text}");
    let findings = rows(&text, "finding");
    assert_eq!(findings.len(), 1, "{text}");
    assert!(
        findings[0].starts_with("finding\tcrates-unlisted\t"),
        "{text}"
    );
}

#[test]
fn it_lists_the_rust_crates_with_their_licences() {
    let output = run_inventory(&["--without-vips", &this_binary()]);
    let text = stdout(&output);
    assert_eq!(output.status.code(), Some(0), "{text}");
    let crates = rows(&text, "crate");
    let named = |name: &str| {
        crates
            .iter()
            .find(|row| row.split('\t').nth(1) == Some(name))
            .unwrap_or_else(|| panic!("no crate row for {name}"))
            .split('\t')
            .collect::<Vec<_>>()
    };
    assert_eq!(named("filesquid-desktop")[3], "MIT");
    assert!(named("tauri")[3].contains("MIT"), "{:?}", named("tauri"));
    assert!(named("filesquid-native").len() == 4);
    assert!(
        crates.iter().all(|row| row.split('\t').count() == 4),
        "{text}"
    );
}

/// Whether a libvips 8 is installed where the script looks for it. Reads the filesystem or
/// runs `ldconfig`.
fn libvips_installed() -> bool {
    if cfg!(target_os = "macos") {
        return ["/opt/homebrew/lib", "/usr/local/lib"]
            .iter()
            .any(|dir| Path::new(dir).join("libvips.42.dylib").exists());
    }
    Command::new("ldconfig")
        .arg("-p")
        .output()
        .map(|output| stdout(&output).contains("libvips.so.42 "))
        .unwrap_or(false)
}

#[test]
fn it_says_when_libvips_is_missing_and_lists_it_when_it_is_installed() {
    let output = run_inventory(&["--no-crates", &this_binary()]);
    let text = stdout(&output);
    if libvips_installed() {
        assert!(rows(&text, "vips")[0].contains("libvips"), "{text}");
        assert!(rows(&text, "finding")
            .iter()
            .all(|row| !row.contains("libvips-missing")));
        return;
    }
    assert_eq!(output.status.code(), Some(3), "{text}");
    assert!(
        rows(&text, "finding")[0].starts_with("finding\tlibvips-missing\t"),
        "{text}"
    );
}
