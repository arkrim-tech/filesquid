//! The worker side of the media workers (Task DE-0.5; ADR 006): what one worker process
//! ([`super::worker_main`]) runs for one request.
//!
//! The worker loads libvips at run time (no build needs libvips headers, and a machine
//! without libvips answers `libvips_unavailable` rather than failing to start), initialises
//! it, and blocks every ImageMagick loader and saver before it touches a file: ImageMagick is
//! never a fallback, even where libvips was built with its Magick module (ADR 006). A libvips
//! too old to block operations is refused. It then answers one request:
//!
//! - `{"op":"probe"}` → `{"ok":true,"libvips":"<version>","magick_blocked":true}`;
//! - `{"op":"thumbnail","source":…,"dest":…,"max_edge":N}` → the still at `source` scaled to
//!   fit `N` pixels, written to `dest` (never the source itself) in the format its extension
//!   names, answered as
//!   `{"ok":true,"width":…,"height":…}`;
//! - anything else → `{"ok":false,"error_code":"<code>"}`. Answers never carry a path.
//!
//! The foreign calls are confined to one private type, `Vips`; each one names the C signature it
//! relies on.

use super::MAX_EDGE;
use libloading::{Library, Symbol};
use serde_json::{json, Value};
use std::ffi::{c_char, c_int, c_void, CStr, CString};
use std::path::{Path, PathBuf};

/// Largest request the worker reads, in bytes.
pub const MAX_REQUEST_BYTES: u64 = 64 * 1024;

/// The libvips 8 shared library under the names each platform gives it.
const LIBRARY_NAMES: [&str; 4] = [
    "libvips.so.42",
    "libvips.42.dylib",
    "/opt/homebrew/lib/libvips.42.dylib",
    "libvips-42.dll",
];

/// GObject, which holds `g_object_unref` where the libvips library does not re-export it
/// (Windows), under the names each platform gives it.
const GOBJECT_NAMES: [&str; 3] = [
    "libgobject-2.0.so.0",
    "libgobject-2.0.0.dylib",
    "libgobject-2.0-0.dll",
];

/// The libvips 8 an app bundle carries, relative to the folder of its executable
/// (`<name>.app/Contents/MacOS`): `Contents/Frameworks` (Task DE-F3.1).
const BUNDLED_LIBRARY: &str = "../Frameworks/libvips.42.dylib";

/// GObject as an app bundle carries it, relative to the folder of its executable.
const BUNDLED_GOBJECT: &str = "../Frameworks/libgobject-2.0.0.dylib";

/// The folder a bundled worker gives libvips as `VIPSHOME`, relative to the folder of its
/// executable. libvips loads its loader modules from `$VIPSHOME/lib/vips-modules-<version>`;
/// the bundle carries none there, so no module from another installation is loaded.
const BUNDLED_VIPS_HOME: &str = "../Resources/vips";

/// The folder of `exe` when `exe` is the executable of a macOS app bundle, that is when it
/// sits in `<name>.app/Contents/MacOS`. Pure.
fn bundle_executable_folder(exe: &Path) -> Option<&Path> {
    let folder = exe.parent()?;
    let contents = folder.parent()?;
    let app = contents.parent()?;
    let is_app = app.extension().is_some_and(|e| e == "app");
    let named = |path: &Path, name: &str| path.file_name().is_some_and(|n| n == name);
    (is_app && named(contents, "Contents") && named(folder, "MacOS")).then_some(folder)
}

/// The libvips libraries a worker started as `exe` tries, in order. Inside a macOS app
/// bundle that is only the copy the bundle carries, so the app never loads another
/// installation's libvips; elsewhere it is the libvips 8 names of each platform. Pure.
pub fn library_candidates(exe: &Path) -> Vec<PathBuf> {
    match bundle_executable_folder(exe) {
        Some(folder) => vec![folder.join(BUNDLED_LIBRARY)],
        None => LIBRARY_NAMES.iter().map(PathBuf::from).collect(),
    }
}

/// The GObject libraries a worker started as `exe` tries, in order, chosen as
/// [`library_candidates`] chooses libvips. Pure.
pub fn gobject_candidates(exe: &Path) -> Vec<PathBuf> {
    match bundle_executable_folder(exe) {
        Some(folder) => vec![folder.join(BUNDLED_GOBJECT)],
        None => GOBJECT_NAMES.iter().map(PathBuf::from).collect(),
    }
}

/// The `VIPSHOME` a worker started as `exe` needs: inside a macOS app bundle the bundle's
/// `Contents/Resources/vips` folder, so libvips looks for loader modules only there (the
/// bundle carries none); elsewhere none. Pure.
pub fn bundled_vips_home(exe: &Path) -> Option<PathBuf> {
    bundle_executable_folder(exe).map(|folder| folder.join(BUNDLED_VIPS_HOME))
}

/// The ImageMagick operations libvips may carry (ImageMagick 6 and ImageMagick 7), blocked with
/// all their subclasses. Blocking an absent class in `vips_operation_block_set` is a no-op.
const MAGICK_OPERATIONS: [&str; 4] = [
    "VipsForeignLoadMagick",
    "VipsForeignLoadMagick7",
    "VipsForeignSaveMagick",
    "VipsForeignSaveMagick7",
];

/// The output formats a thumbnail may be written in, by file extension.
const OUTPUT_EXTENSIONS: [&str; 4] = ["png", "jpg", "jpeg", "webp"];

/// Whether `dest` names an output format a worker writes. Pure.
pub fn writable(dest: &Path) -> bool {
    let extension = dest
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or_default();
    OUTPUT_EXTENSIONS.contains(&extension.to_ascii_lowercase().as_str())
}

/// Whether `dest` names the file `source` names (both resolved, the destination through
/// its folder when it does not exist yet), so a thumbnail can never overwrite its original.
/// Reads filesystem metadata.
pub fn same_file(source: &Path, dest: &Path) -> bool {
    let Ok(source) = source.canonicalize() else {
        return false;
    };
    resolved_destination(dest).is_some_and(|dest| dest == source)
}

/// `dest` with its folder resolved, whether or not the file exists yet. Reads filesystem
/// metadata.
fn resolved_destination(dest: &Path) -> Option<std::path::PathBuf> {
    if let Ok(found) = dest.canonicalize() {
        return Some(found);
    }
    let name = dest.file_name()?;
    let parent = dest.parent().filter(|p| !p.as_os_str().is_empty());
    let folder = parent.unwrap_or(Path::new(".")).canonicalize().ok()?;
    Some(folder.join(name))
}

/// The JSON answer line to the JSON `request`. Loads libvips and reads and writes files.
pub fn serve(request: &str) -> String {
    let answer = match serde_json::from_str::<Value>(request) {
        Ok(request) => answer(&request),
        Err(_) => refusal("invalid_request"),
    };
    answer.to_string()
}

/// The answer to one parsed request.
fn answer(request: &Value) -> Value {
    match request["op"].as_str() {
        Some("probe") => with_vips(|vips| {
            Ok(json!({ "ok": true, "libvips": vips.version(), "magick_blocked": true }))
        }),
        Some("thumbnail") => thumbnail(request),
        _ => refusal("invalid_request"),
    }
}

/// The answer to a thumbnail request: its fields checked, then libvips run.
fn thumbnail(request: &Value) -> Value {
    let source = request["source"].as_str().unwrap_or_default();
    let dest = request["dest"].as_str().unwrap_or_default();
    let edge = request["max_edge"].as_u64().unwrap_or(0);
    let valid = !source.is_empty() && (1..=u64::from(MAX_EDGE)).contains(&edge);
    let nul = source.contains('\0') || dest.contains('\0');
    if !valid || nul || !writable(Path::new(dest)) {
        return refusal("invalid_request");
    }
    if !Path::new(source).is_file() {
        return refusal("source_unreadable");
    }
    if same_file(Path::new(source), Path::new(dest)) {
        return refusal("invalid_request");
    }
    let edge = c_int::try_from(edge).unwrap_or(1);
    with_vips(|vips| vips.thumbnail(source, dest, edge))
}

/// Run `work` with libvips loaded and ImageMagick blocked, answering its refusal code on
/// failure.
fn with_vips(work: impl FnOnce(&Vips) -> Result<Value, &'static str>) -> Value {
    match Vips::load().and_then(|vips| work(&vips)) {
        Ok(answer) => answer,
        Err(code) => refusal(code),
    }
}

/// A refusal answer. Pure.
fn refusal(code: &str) -> Value {
    json!({ "ok": false, "error_code": code })
}

/// libvips, loaded, initialised and with ImageMagick blocked, and GObject when it could be
/// loaded beside it.
struct Vips {
    lib: Library,
    gobject: Option<Library>,
}

impl Vips {
    /// Load the first libvips the platform has, initialise it and block ImageMagick.
    ///
    /// # Errors
    /// `libvips_unavailable` when none loads, it cannot be initialised, or it cannot block
    /// operations (libvips older than 8.13).
    fn load() -> Result<Self, &'static str> {
        let exe = std::env::current_exe().map_err(|_| "libvips_unavailable")?;
        let lib = library_candidates(&exe)
            .iter()
            // SAFETY: loading libvips runs its library constructors, which only register
            // GLib types; nothing else in this process uses GLib.
            .find_map(|name| unsafe { Library::new(name) }.ok())
            .ok_or("libvips_unavailable")?;
        // SAFETY: as above; GObject is already loaded as a dependency of libvips.
        let gobject = gobject_candidates(&exe)
            .iter()
            .find_map(|name| unsafe { Library::new(name) }.ok());
        let vips = Self { lib, gobject };
        vips.init()?;
        vips.block_magick()?;
        Ok(vips)
    }

    /// The symbol `name` (NUL-terminated) as type `T`.
    ///
    /// # Errors
    /// `libvips_unavailable` when the library has no such symbol.
    fn symbol<T>(&self, name: &[u8]) -> Result<Symbol<'_, T>, &'static str> {
        // SAFETY: every caller names the C signature `T` the libvips 8 API documents for
        // `name`.
        unsafe { self.lib.get(name) }.map_err(|_| "libvips_unavailable")
    }

    /// `void g_object_unref(gpointer)`: from libvips where it re-exports it, otherwise from
    /// GObject (as on Windows).
    ///
    /// # Errors
    /// `libvips_unavailable` when neither library has it.
    fn unref(&self) -> Result<Symbol<'_, unsafe extern "C" fn(*mut c_void)>, &'static str> {
        let name = b"g_object_unref\0";
        if let Ok(found) = self.symbol(name) {
            return Ok(found);
        }
        let gobject = self.gobject.as_ref().ok_or("libvips_unavailable")?;
        // SAFETY: `g_object_unref` has the GObject signature `void (gpointer)`.
        unsafe { gobject.get(name) }.map_err(|_| "libvips_unavailable")
    }

    /// `int vips_init(const char *argv0)`, once per process.
    fn init(&self) -> Result<(), &'static str> {
        let init = self.symbol::<unsafe extern "C" fn(*const c_char) -> c_int>(b"vips_init\0")?;
        // SAFETY: a NUL-terminated name; the first libvips call of this process.
        match unsafe { init(c"filesquid-media".as_ptr()) } {
            0 => Ok(()),
            _ => Err("libvips_unavailable"),
        }
    }

    /// `void vips_operation_block_set(const char *name, gboolean state)` for every
    /// ImageMagick operation.
    fn block_magick(&self) -> Result<(), &'static str> {
        let block = self
            .symbol::<unsafe extern "C" fn(*const c_char, c_int)>(b"vips_operation_block_set\0")?;
        for name in MAGICK_OPERATIONS {
            let name = CString::new(name).map_err(|_| "libvips_unavailable")?;
            // SAFETY: a NUL-terminated class name; blocking an unknown class is a no-op.
            unsafe { block(name.as_ptr(), 1) };
        }
        Ok(())
    }

    /// `const char *vips_version_string(void)`.
    fn version(&self) -> String {
        let Ok(version) =
            self.symbol::<unsafe extern "C" fn() -> *const c_char>(b"vips_version_string\0")
        else {
            return "unknown".into();
        };
        // SAFETY: libvips answers a static NUL-terminated string.
        let text = unsafe { version() };
        match text.is_null() {
            true => "unknown".into(),
            // SAFETY: checked non-null above; the string is static.
            false => unsafe { CStr::from_ptr(text) }
                .to_string_lossy()
                .into_owned(),
        }
    }

    /// `int vips_thumbnail(const char *filename, VipsImage **out, int width, ..., NULL)` with
    /// `"height"`, then `int vips_image_write_to_file(VipsImage *, const char *, ..., NULL)`,
    /// the size getters and `g_object_unref`.
    ///
    /// # Errors
    /// `invalid_request` for a path with a NUL byte; `unsupported_format` when libvips (with
    /// ImageMagick blocked) cannot decode the source; `write_failed`.
    fn thumbnail(&self, source: &str, dest: &str, edge: c_int) -> Result<Value, &'static str> {
        type Thumbnail = unsafe extern "C" fn(*const c_char, *mut *mut c_void, c_int, ...) -> c_int;
        type Write = unsafe extern "C" fn(*mut c_void, *const c_char, ...) -> c_int;
        type Size = unsafe extern "C" fn(*const c_void) -> c_int;
        let thumbnail = self.symbol::<Thumbnail>(b"vips_thumbnail\0")?;
        let write = self.symbol::<Write>(b"vips_image_write_to_file\0")?;
        let width = self.symbol::<Size>(b"vips_image_get_width\0")?;
        let height = self.symbol::<Size>(b"vips_image_get_height\0")?;
        let unref = self.unref()?;
        let source = CString::new(source).map_err(|_| "invalid_request")?;
        let dest = CString::new(dest).map_err(|_| "invalid_request")?;
        let mut image: *mut c_void = std::ptr::null_mut();
        let none = std::ptr::null::<c_char>();
        // SAFETY: NUL-terminated strings, a valid out pointer, and the option list ends with
        // NULL as the variadic API requires.
        let made = unsafe {
            thumbnail(
                source.as_ptr(),
                &mut image,
                edge,
                c"height".as_ptr(),
                edge,
                none,
            )
        };
        if made != 0 || image.is_null() {
            return Err("unsupported_format");
        }
        // SAFETY: `image` is the live image libvips just made; it is released once, below.
        let (w, h) = unsafe { (width(image), height(image)) };
        // SAFETY: as above; the option list ends with NULL.
        let written = unsafe { write(image, dest.as_ptr(), none) };
        // SAFETY: releases the one reference `vips_thumbnail` gave this call.
        unsafe { unref(image) };
        match written {
            0 => Ok(json!({ "ok": true, "width": w, "height": h })),
            _ => Err("write_failed"),
        }
    }
}
