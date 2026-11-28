"""Keep source replays out of shared fixtures/assets and existing exports."""
from pathlib import Path

REPO = Path(__file__).resolve().parents[3]
ROOTS = (REPO / 'target', REPO.parent.parent / 'work')


def export_path(value, *, fresh):
    requested = Path(value).absolute()
    # Check before resolving: an existing or dangling link is never an export.
    for parent in (requested, *requested.parents):
        assert not parent.is_symlink(), 'export path contains a symlink: ' + str(parent)
    resolved = requested.resolve()
    assert any(resolved.is_relative_to(root.resolve()) and resolved != root.resolve()
               for root in ROOTS), 'export must be inside target/ or workspace work/'
    if fresh:
        assert not resolved.exists(), 'use a fresh export path: ' + str(resolved)
    else:
        assert resolved.is_dir(), 'missing export directory: ' + str(resolved)
    return resolved
