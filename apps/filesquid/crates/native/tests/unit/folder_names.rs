//! Task API-F2.31 (API-S-034 **Folder and volume names**, DE-S-017; owner decision 2026-11-02):
//! the desktop reads the name of a library folder and of the volume that holds it. The folder
//! name is the folder's own last path component; the volume name is the name of the mount
//! point of an external or removable volume (`/Volumes/<name>` on macOS, `/media/<name>`,
//! `/media/<user>/<name>` or `/run/media/<user>/<name>` on Linux) and `None` for any other
//! mount, the system disk and administrator mounts under `/mnt` included; on Linux a device
//! boundary counts as a mount point only when the mount table lists it, so a btrfs subvolume
//! is no volume. A folder that cannot be reached answers no name at all.

use filesquid_api::local_library::{FolderNames, LibraryRegistry};
use filesquid_native::folder_names::{
    is_listed_mount_point, mount_point_of, read_folder_names, volume_name_of_mount,
};
use filesquid_native::HostLocations;
use std::path::{Path, PathBuf};

/// A fresh, empty scratch directory for one test, removed when the guard is dropped, so a
/// failed assertion leaves nothing behind (AGENTS.md section 23). It lives under the system
/// temporary directory, as every native test fixture does; the hook points that at a
/// per-task scratch folder. Filesystem I/O.
struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("f231-names-{name}-{}", std::process::id()));
        if dir.exists() {
            std::fs::remove_dir_all(&dir).expect("stale test directory");
        }
        std::fs::create_dir_all(&dir).expect("dir");
        Self(dir)
    }

    /// The directory.
    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        if let Err(err) = std::fs::remove_dir_all(&self.0) {
            eprintln!("scratch directory not removed: {err}");
        }
    }
}

#[test]
fn the_volume_name_is_the_mount_point_name_of_an_external_volume_only() {
    let cases: [(&str, Option<&str>); 10] = [
        ("/Volumes/Photos SSD", Some("Photos SSD")),
        ("/media/Backup", Some("Backup")),
        ("/media/ana/Photos SSD", Some("Photos SSD")),
        ("/run/media/ana/Backup 2", Some("Backup 2")),
        ("/mnt/archive", None),
        ("/", None),
        ("/home", None),
        ("/Users", None),
        ("/System/Volumes/Data", None),
        ("/Volumes", None),
    ];
    for (point, name) in cases {
        assert_eq!(
            volume_name_of_mount(Path::new(point)).as_deref(),
            name,
            "{point}"
        );
    }
    assert_eq!(
        volume_name_of_mount(Path::new("/Volumes/a\u{7}b")).as_deref(),
        Some("ab"),
        "the safe transformation of API-S-005"
    );
}

#[test]
fn a_folder_answers_its_own_name_and_the_volume_of_its_mount_point() {
    let scratch = Scratch::new("read");
    let dir = scratch.path().to_path_buf();
    let folder = dir.join("Family archive");
    std::fs::create_dir_all(&folder).expect("folder");
    let names = read_folder_names(&folder);
    assert_eq!(names.folder_name.as_deref(), Some("Family archive"));
    #[cfg(unix)]
    {
        let point = mount_point_of(&folder).expect("a mount point");
        let canonical = folder.canonicalize().expect("canonical");
        assert!(canonical.starts_with(&point));
        assert_eq!(names.volume_name, volume_name_of_mount(&point));
    }
    #[cfg(not(unix))]
    {
        assert_eq!(mount_point_of(&folder), None, "no device numbers here");
        assert_eq!(names.volume_name, None);
    }
    let text = format!("{names:?}");
    let parent = dir.file_name().expect("name").to_string_lossy().to_string();
    assert!(!text.contains(&parent), "no parent folder: {text}");
    std::fs::remove_dir_all(&folder).expect("gone");
    assert_eq!(read_folder_names(&folder), FolderNames::default());
}

#[test]
fn the_registry_answers_a_registered_folder_s_names_and_none_once_it_is_gone() {
    let scratch = Scratch::new("registry");
    let dir = scratch.path().to_path_buf();
    let folder = dir.join("Picked library");
    std::fs::create_dir_all(&folder).expect("folder");
    std::fs::create_dir_all(dir.join("data")).expect("data dir");
    let locations = HostLocations::new(&dir.join("data"));
    let location = locations.register(&folder).expect("registered");
    let names = locations.folder_names(&location);
    assert_eq!(names.folder_name.as_deref(), Some("Picked library"));
    assert_eq!(
        locations.folder_names("loc-unknown"),
        FolderNames::default()
    );
    std::fs::rename(&folder, dir.join("Moved away")).expect("moved");
    assert_eq!(
        locations.folder_names(&location),
        FolderNames::default(),
        "a folder that cannot be reached now has no names"
    );
}

/// A mount point that cannot be verified within the ancestor cap is no mount point, so an
/// ordinary folder is never reported as a volume.
#[test]
fn a_folder_deeper_than_the_ancestor_cap_answers_no_mount_point_and_no_volume() {
    let scratch = Scratch::new("deep");
    let dir = scratch.path().to_path_buf();
    let mut folder = dir.clone();
    for _ in 0..300 {
        folder.push("d");
    }
    std::fs::create_dir_all(&folder).expect("deep folder");
    assert_eq!(
        mount_point_of(&folder),
        None,
        "the cap is reached before the boundary"
    );
    let names = read_folder_names(&folder);
    assert_eq!(names.folder_name.as_deref(), Some("d"));
    assert_eq!(names.volume_name, None);
}

/// A device boundary is a mount point only when the mount table lists it: a btrfs subvolume
/// changes the device number without being mounted, so it must not be named as a volume.
#[test]
fn only_a_point_the_mount_table_lists_is_a_mount_point() {
    let table = "\
22 1 0:21 / / rw,relatime shared:1 - btrfs /dev/sda2 rw,subvol=/@
36 22 8:17 / /media/ana/Photos\\040SSD rw,nosuid shared:9 - exfat /dev/sdb1 rw
37 22 8:33 / /media/Backup rw,nosuid shared:10 - ext4 /dev/sdc1 rw
";
    assert!(is_listed_mount_point(table, Path::new("/")));
    assert!(is_listed_mount_point(table, Path::new("/media/Backup")));
    assert!(
        is_listed_mount_point(table, Path::new("/media/ana/Photos SSD")),
        "octal escapes are decoded"
    );
    assert!(
        !is_listed_mount_point(table, Path::new("/media/snapshots")),
        "a subvolume that is not mounted is no mount point"
    );
    assert!(!is_listed_mount_point(table, Path::new("/media/Back")));
    assert!(!is_listed_mount_point("", Path::new("/media/Backup")));
}
