import zipfile
from pathlib import Path
from gta6_mod_manager.core import ModManager

def make_zip(path: Path, file_name: str, content: bytes):
    with zipfile.ZipFile(path, "w") as z:
        z.writestr(file_name, content)

def test_conflict_and_safe_install(tmp_path):
    mm = ModManager(tmp_path / "profile")
    a = tmp_path / "a.zip"; b = tmp_path / "b.zip"
    make_zip(a, "scripts/a.bin", b"a")
    make_zip(b, "scripts/a.bin", b"b")
    mm.install(a)
    _, conflicts = mm.install(b)
    assert conflicts
    assert (mm.game / "scripts/a.bin").read_bytes() == b"a"
