#!/usr/bin/env python3
"""Tests of the archive layer isolation check (`archive_isolation.py`).

Purpose:
    Each test writes a throwaway Cargo workspace of manifests under `TMPDIR`
    and asserts what the check reports for it. One test per forbidden edge
    proves that the gate fails on it: a module crate, `filesquid-server` or
    `filesquid-desktop` that depends on `filesquid-archive` (directly, as an
    optional, build or dev dependency, under another name, or through
    `filesquid-cli`), and a `filesquid-cli` dependency that a `wasm32` or
    Windows build would link. The last test runs the check on this
    repository's own workspace.

Usage:
    python3 scripts/lib/test_archive_isolation.py
"""
import pathlib
import sys
import tempfile
import unittest

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))

import archive_isolation  # noqa: E402

ROOT = pathlib.Path(__file__).resolve().parents[2]
CRATES = ["core", "ocfl", "metadata", "prov", "c2pa", "api", "native", "cli", "server", "desktop", "archive"]
NATIVE_TABLE = "[target.'cfg(any(target_os = \"linux\", target_os = \"macos\"))'.dependencies]"
ARCHIVE_DEP = 'filesquid-archive = { path = "../archive" }'


def write_workspace(root: pathlib.Path, extra: dict, workspace_extra: str = "") -> None:
    """Write a fixture workspace of the eleven FileSquid crates.

    Args:
        root: Directory that becomes the workspace root.
        extra: Manifest text appended to a crate's manifest, by crate directory.
        workspace_extra: Optional text appended to the workspace `Cargo.toml`.

    Returns:
        None. Every crate gets a `Cargo.toml` with its package name.
    """
    members = ", ".join(f'"crates/{crate}"' for crate in CRATES)
    (root / "Cargo.toml").write_text(f"[workspace]\nmembers = [{members}]\n{workspace_extra}")
    for crate in CRATES:
        manifest = root / "crates" / crate / "Cargo.toml"
        manifest.parent.mkdir(parents=True)
        text = f'[package]\nname = "filesquid-{crate}"\nversion = "0.1.0"\n'
        manifest.write_text(text + extra.get(crate, ""))


def problems_of(extra: dict, workspace_extra: str = "") -> list:
    """Return what the check reports for a fixture workspace.

    Args:
        extra: Manifest text appended per crate directory, as `write_workspace` takes it.
        workspace_extra: Optional text appended to the workspace `Cargo.toml`.

    Returns:
        The list of problem lines; empty when the graph is allowed.
    """
    with tempfile.TemporaryDirectory(prefix="an-1.0-isolation-") as tmp:
        root = pathlib.Path(tmp)
        write_workspace(root, extra, workspace_extra)
        return archive_isolation.problems(
            archive_isolation.read_manifests(root),
            archive_isolation.read_workspace_deps(root),
        )


class AllowedGraph(unittest.TestCase):
    """Graphs the check accepts."""

    def test_no_edge_at_all_passes(self):
        self.assertEqual(problems_of({}), [])

    def test_cli_native_target_dependency_passes(self):
        extra = {"cli": f"\n{NATIVE_TABLE}\n{ARCHIVE_DEP}\n",
                 "archive": '\n[dependencies]\nfilesquid-ocfl = { path = "../ocfl" }\n'}
        self.assertEqual(problems_of(extra), [])

    def test_optional_cli_native_target_dependency_passes(self):
        dep = 'filesquid-archive = { path = "../archive", optional = true }'
        self.assertEqual(problems_of({"cli": f"\n{NATIVE_TABLE}\n{dep}\n"}), [])


class ForbiddenEdges(unittest.TestCase):
    """Every forbidden edge makes the check fail and names the crate."""

    def assert_refused(self, extra: dict, crate: str) -> None:
        """Assert the fixture is refused with a line naming `crate`."""
        found = problems_of(extra)
        self.assertTrue(found, "the forbidden edge was accepted")
        self.assertTrue(any(crate in line for line in found), found)

    def test_module_crate_dependency_fails(self):
        for crate in ["core", "ocfl", "metadata", "prov", "c2pa", "api", "native"]:
            with self.subTest(crate=crate):
                self.assert_refused({crate: f"\n[dependencies]\n{ARCHIVE_DEP}\n"}, f"filesquid-{crate}")

    def test_server_optional_dependency_fails(self):
        dep = 'filesquid-archive = { path = "../archive", optional = true }'
        self.assert_refused({"server": f"\n[dependencies]\n{dep}\n"}, "filesquid-server")

    def test_desktop_dev_dependency_fails(self):
        self.assert_refused({"desktop": f"\n[dev-dependencies]\n{ARCHIVE_DEP}\n"}, "filesquid-desktop")

    def test_build_dependency_fails(self):
        self.assert_refused({"api": f"\n[build-dependencies]\n{ARCHIVE_DEP}\n"}, "filesquid-api")

    def test_native_target_table_of_a_module_fails(self):
        self.assert_refused({"metadata": f"\n{NATIVE_TABLE}\n{ARCHIVE_DEP}\n"}, "filesquid-metadata")

    def test_renamed_dependency_fails(self):
        dep = 'layer = { package = "filesquid_archive", path = "../archive" }'
        self.assert_refused({"server": f"\n[dependencies]\n{dep}\n"}, "filesquid-server")

    def test_cli_dependency_on_every_target_fails(self):
        self.assert_refused({"cli": f"\n[dependencies]\n{ARCHIVE_DEP}\n"}, "filesquid-cli")

    def test_cli_dependency_on_a_wasm_target_fails(self):
        table = "[target.'cfg(any(target_os = \"linux\", target_arch = \"wasm32\"))'.dependencies]"
        self.assert_refused({"cli": f"\n{table}\n{ARCHIVE_DEP}\n"}, "filesquid-cli")

    def test_cli_dev_dependency_outside_the_native_table_fails(self):
        self.assert_refused({"cli": f"\n[dev-dependencies]\n{ARCHIVE_DEP}\n"}, "filesquid-cli")

    def test_cli_build_dependency_in_native_target_table_fails(self):
        table = "[target.'cfg(any(target_os = \"linux\", target_os = \"macos\"))'.build-dependencies]"
        self.assert_refused({"cli": f"\n{table}\n{ARCHIVE_DEP}\n"}, "filesquid-cli")

    def test_workspace_inherited_alias_fails(self):
        ws_extra = '\n[workspace.dependencies]\nlayer = { package = "filesquid-archive", path = "crates/archive" }\n'
        found = problems_of({"server": "\n[dependencies]\nlayer = { workspace = true }\n"}, ws_extra)
        self.assertTrue(found, "workspace-inherited alias was accepted")
        self.assertTrue(any("filesquid-server" in line for line in found), found)

    def test_edge_through_the_cli_fails(self):
        extra = {"cli": f"\n{NATIVE_TABLE}\n{ARCHIVE_DEP}\n",
                 "server": '\n[dependencies]\nfilesquid-cli = { path = "../cli" }\n'}
        self.assert_refused(extra, "filesquid-server")

    def test_missing_archive_crate_fails(self):
        with tempfile.TemporaryDirectory(prefix="an-1.0-isolation-") as tmp:
            root = pathlib.Path(tmp)
            write_workspace(root, {})
            manifests = archive_isolation.read_manifests(root)
            del manifests["filesquid-archive"]
            self.assertTrue(archive_isolation.problems(manifests))


class Repository(unittest.TestCase):
    """The check on this repository's own workspace."""

    def test_the_filesquid_workspace_passes(self):
        ws = ROOT / "apps" / "filesquid"
        manifests = archive_isolation.read_manifests(ws)
        ws_deps = archive_isolation.read_workspace_deps(ws)
        self.assertTrue("filesquid-archive" in manifests, "the archive crate is not a workspace member")
        self.assertEqual(archive_isolation.problems(manifests, ws_deps), [])


if __name__ == "__main__":
    unittest.main()
