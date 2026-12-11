//! The free space of the volume an import stages on (Task DE-F3.7, SRS-NFR-003): a port the
//! import worker reads before each file, so the reserve rule can be tested with a volume the
//! test sets, and so no test depends on how full the machine's own disk is. A host passes
//! [`HostVolume`], which reads the real volume.

use std::path::Path;

/// The space of one volume, in bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VolumeBytes {
    /// The bytes the calling user may still write.
    pub free: u64,
    /// The volume's capacity.
    pub total: u64,
}

/// Reads the space of the volume that holds a folder.
///
/// Implementations MUST answer `None` when the volume cannot be read, never a guess: the
/// import then suspends its job instead of staging blind.
pub trait VolumeSpace: Send + Sync + std::fmt::Debug {
    /// The space of the volume holding `dir`, or `None` when it cannot be read. Reads the
    /// volume.
    fn read(&self, dir: &Path) -> Option<VolumeBytes>;
}

/// The real volume, read through the operating system (`fs4`).
#[derive(Debug, Clone, Copy, Default)]
pub struct HostVolume;

impl VolumeSpace for HostVolume {
    fn read(&self, dir: &Path) -> Option<VolumeBytes> {
        let free = fs4::available_space(dir).ok()?;
        let total = fs4::total_space(dir).ok()?;
        Some(VolumeBytes { free, total })
    }
}
