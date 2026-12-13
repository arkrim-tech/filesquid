#!/usr/bin/env python3
"""Check that only native `fsquid` builds link the archive layer crate.

Purpose:
    `filesquid-archive` is the archive layer of ADR 043. It is shipped in the
    one `fsquid` binary and nowhere else: no module crate, `filesquid-server`,
    `filesquid-desktop` or `wasm32` build may link it (SRS-F-068, AR-S-002).
    This check reads the manifests of the FileSquid Cargo workspace, builds no
    code and calls no program, and fails when:

    1. a workspace crate other than `filesquid-cli` depends on
       `filesquid-archive`, in any table (normal, build or dev), optional or
       not, under any name;
    2. `filesquid-cli` depends on it outside the one target table that only
       native Linux and macOS builds read, so a `wasm32` or Windows build
       would link it;
    3. a workspace crate reaches it through another crate (today that can only
       be through `filesquid-cli`);
    4. the crate is missing from the workspace.

    `read_manifests` does the file reads. `edges`, `reaching` and `problems`
    are pure.

Usage:
    python3 scripts/lib/archive_isolation.py   (from the repository root)

Returns:
    Exit code 0 when the graph is allowed, 1 otherwise. Each problem is
    printed on its own line.
"""
import pathlib
import re
import sys
import tomllib
from dataclasses import dataclass

ROOT = pathlib.Path(__file__).resolve().parents[2]
WORKSPACE = ROOT / "apps" / "filesquid"
ARCHIVE = "filesquid-archive"
ALLOWED_DEPENDENT = "filesquid-cli"
ALLOWED_TARGET = 'cfg(any(target_os="linux",target_os="macos"))'
TABLES = ("dependencies", "build-dependencies", "dev-dependencies")
# Most workspace members read, and most passes of the reachability walk (AGENTS.md section 22).
MAX_CRATES = 256


@dataclass(frozen=True)
class Edge:
    """One dependency entry of a manifest.

    Attributes:
        package: Package depended on, lower case with `-` for `_`.
        table: `dependencies`, `build-dependencies` or `dev-dependencies`.
        target: The `cfg(...)` or triple of a target table without spaces, or "" for every target.
    """

    package: str
    table: str
    target: str


def normalise(name: str) -> str:
    """Return a package name in one spelling (Cargo reads `_` and `-` alike).

    Args:
        name: A package or dependency key.

    Returns:
        The lower-case name with `_` replaced by `-`.
    """
    return name.strip().lower().replace("_", "-")


def resolve_package(key: str, spec, workspace_deps: dict) -> str:
    """Resolve the real package name for a dependency entry.

    Args:
        key: Dependency key in the member manifest.
        spec: Version string or inline table from the member manifest.
        workspace_deps: Parsed `[workspace.dependencies]` table, normalised by key.

    Returns:
        Normalised package name, resolving `package = "..."` renames and
        `workspace = true` inheritance.
    """
    if isinstance(spec, dict):
        if "package" in spec:
            return normalise(spec["package"])
        if spec.get("workspace") is True:
            ws_spec = workspace_deps.get(normalise(key))
            if isinstance(ws_spec, dict) and "package" in ws_spec:
                return normalise(ws_spec["package"])
    return normalise(key)


def table_edges(table: dict, kind: str, target: str, workspace_deps: dict | None = None) -> list:
    """Return the edges of one dependency table.

    Args:
        table: The parsed table: dependency key to version string or inline table.
        kind: The table's kind, one of `TABLES`.
        target: The owning target expression without spaces, or "".
        workspace_deps: Optional normalised `[workspace.dependencies]` table.

    Returns:
        One `Edge` per entry; `package = "..."` renames and workspace-inherited
        aliases name the real package.
    """
    ws_deps = workspace_deps or {}
    found = []
    for key, spec in table.items():
        package = resolve_package(key, spec, ws_deps)
        found.append(Edge(package, kind, target))
    return found


def edges(manifest: dict, workspace_deps: dict | None = None) -> list:
    """Return every dependency edge of a parsed `Cargo.toml`.

    Args:
        manifest: The parsed manifest.
        workspace_deps: Optional normalised `[workspace.dependencies]` table.

    Returns:
        The edges of the three dependency tables, for every target and for each target table.
    """
    found = []
    for kind in TABLES:
        found += table_edges(manifest.get(kind, {}), kind, "", workspace_deps)
    for target, tables in manifest.get("target", {}).items():
        for kind in TABLES:
            found += table_edges(tables.get(kind, {}), kind, re.sub(r"\s+", "", target), workspace_deps)
    return found


def read_workspace_deps(workspace: pathlib.Path) -> dict:
    """Read `[workspace.dependencies]` from the workspace `Cargo.toml`.

    Args:
        workspace: Directory that holds the workspace `Cargo.toml`.

    Returns:
        Mapping from normalised dependency key to its workspace spec.
    """
    with open(workspace / "Cargo.toml", "rb") as handle:
        raw = tomllib.load(handle).get("workspace", {}).get("dependencies", {})
    return {normalise(key): spec for key, spec in raw.items()}


def read_manifests(workspace: pathlib.Path) -> dict:
    """Read the manifest of every member of a Cargo workspace (file reads only).

    Args:
        workspace: Directory that holds the workspace `Cargo.toml`.

    Returns:
        Parsed member manifests by normalised package name.

    Raises:
        ValueError: when the workspace lists more than `MAX_CRATES` members.
    """
    with open(workspace / "Cargo.toml", "rb") as handle:
        members = tomllib.load(handle).get("workspace", {}).get("members", [])
    if len(members) > MAX_CRATES:
        raise ValueError(f"more than {MAX_CRATES} workspace members; raise MAX_CRATES after review")
    manifests = {}
    for member in members:
        with open(workspace / member / "Cargo.toml", "rb") as handle:
            manifest = tomllib.load(handle)
        manifests[normalise(manifest["package"]["name"])] = manifest
    return manifests


def reaching(graph: dict, goal: str) -> set:
    """Return the crates that reach `goal` through one or more edges.

    Args:
        graph: Crate name to the set of crate names it depends on.
        goal: The crate to reach.

    Returns:
        Every crate with a path to `goal`. Each pass adds at least one crate,
        and a graph of at most `MAX_CRATES` crates is complete within that many passes.

    Raises:
        ValueError: when the walk has not ended after `MAX_CRATES` passes.
    """
    found = {name for name, deps in graph.items() if goal in deps}
    for _ in range(MAX_CRATES):
        more = {name for name, deps in graph.items() if deps & found} - found
        if not more:
            return found
        found |= more
    raise ValueError(f"the dependency walk did not end within {MAX_CRATES} passes")


def direct_problems(name: str, crate_edges: list) -> list:
    """Return the problems of one crate's direct edges onto the archive crate.

    Args:
        name: The depending crate.
        crate_edges: Its edges, from `edges`.

    Returns:
        One line per forbidden edge.
    """
    found = []
    for edge in crate_edges:
        if edge.package != ARCHIVE:
            continue
        where = f"[{edge.table}]" if not edge.target else f"[target.'{edge.target}'.{edge.table}]"
        if name != ALLOWED_DEPENDENT:
            found.append(f"{name} depends on {ARCHIVE} in {where}: only {ALLOWED_DEPENDENT} may "
                         "(ADR 043, AR-S-002). Remove the dependency.")
        elif edge.table != "dependencies" or edge.target != ALLOWED_TARGET:
            found.append(f"{name} depends on {ARCHIVE} in {where}: the dependency must sit in "
                         "[target.'cfg(any(target_os = \"linux\", target_os = \"macos\"))'.dependencies] "
                         "so that no wasm32, Windows or build-script build links it (C-098, AR-S-002).")
    return found


def problems(manifests: dict, workspace_deps: dict | None = None) -> list:
    """Return every reason the workspace graph is not allowed.

    Args:
        manifests: Parsed manifests by package name, from `read_manifests`.
        workspace_deps: Optional normalised `[workspace.dependencies]` table.

    Returns:
        Problem lines; empty when only native `fsquid` builds link the archive crate.
    """
    if ARCHIVE not in manifests:
        return [f"{ARCHIVE} is not a member of the workspace: add crates/archive to the members "
                "of apps/filesquid/Cargo.toml (ADR 043 Decision 4)."]
    by_crate = {name: edges(manifest, workspace_deps) for name, manifest in manifests.items()}
    found = []
    for name in sorted(by_crate):
        found += direct_problems(name, by_crate[name])
    graph = {name: {edge.package for edge in crate_edges} for name, crate_edges in by_crate.items()}
    direct = {name for name, deps in graph.items() if ARCHIVE in deps}
    for name in sorted(reaching(graph, ARCHIVE) - direct - {ARCHIVE}):
        found.append(f"{name} reaches {ARCHIVE} through another workspace crate: only "
                     f"{ALLOWED_DEPENDENT} may link it (ADR 043, AR-S-002). Remove that dependency.")
    return found


def main() -> int:
    """Run the check on the FileSquid workspace and print the result.

    Returns:
        Process exit code: 0 when the graph is allowed, 1 otherwise.
    """
    found = problems(read_manifests(WORKSPACE), read_workspace_deps(WORKSPACE))
    for line in found:
        print(f"❌ {line}")
    print("OK: only native fsquid builds link filesquid-archive" if not found
          else f"{len(found)} forbidden edge(s) onto {ARCHIVE}")
    return 1 if found else 0


if __name__ == "__main__":
    sys.exit(main())
