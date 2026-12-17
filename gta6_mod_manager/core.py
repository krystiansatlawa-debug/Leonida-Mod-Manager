from __future__ import annotations

import hashlib
import json
import shutil
import subprocess
import tempfile
import zipfile
from dataclasses import asdict, dataclass, field
from datetime import datetime, timezone
from pathlib import Path


SINGLETON_NAMES = {"xinput1_4.dll", "xinput1_3.dll", "ScriptHookVI.dll", "vise_core.dll"}


def sha256(path: Path) -> str:
    h = hashlib.sha256()
    with path.open("rb") as f:
        for block in iter(lambda: f.read(1024 * 1024), b""):
            h.update(block)
    return h.hexdigest()


@dataclass
class FileRecord:
    path: str
    hash: str


@dataclass
class ModRecord:
    mod_id: str
    name: str
    version: str
    archive: str
    installed_at: str
    files: list[FileRecord] = field(default_factory=list)
    requires: list[str] = field(default_factory=list)
    conflicts_with: list[str] = field(default_factory=list)
    load_after: list[str] = field(default_factory=list)
    update_source: str | None = None


class ModManager:
    def __init__(self, profile: Path):
        self.profile = profile
        # One canonical installation directory for every mod.
        self.game = profile / "mods"
        self.backups = profile / "backups"
        self.state_file = profile / "state.json"
        self.profile.mkdir(parents=True, exist_ok=True)
        self.game.mkdir(exist_ok=True)
        self.backups.mkdir(exist_ok=True)

    def state(self) -> dict:
        if not self.state_file.exists():
            return {"mods": []}
        return json.loads(self.state_file.read_text(encoding="utf-8"))

    def save(self, data: dict) -> None:
        tmp = self.state_file.with_suffix(".tmp")
        tmp.write_text(json.dumps(data, indent=2, ensure_ascii=False), encoding="utf-8")
        tmp.replace(self.state_file)

    def inspect_archive(self, archive: Path) -> ModRecord:
        if archive.suffix.lower() == ".rar":
            with tempfile.TemporaryDirectory() as temp:
                self._extract_external(archive, Path(temp))
                return self._inspect_directory(Path(temp), archive.name)
        if archive.suffix.lower() != ".zip":
            raise ValueError("Obsługiwane są archiwa ZIP i RAR.")
        with zipfile.ZipFile(archive) as z:
            files = [x for x in z.infolist() if not x.is_dir()]
            names = [Path(x.filename).as_posix().lstrip("/") for x in files]
            manifest = None
            for candidate in ("mod.json", "manifest.json", "gta6-mod.json"):
                if candidate in names:
                    manifest = json.loads(z.read(candidate))
                    break
            mod_id = (manifest or {}).get("id") or archive.stem.lower().replace(" ", "-")
            name = (manifest or {}).get("name") or archive.stem
            version = str((manifest or {}).get("version") or "unknown")
            requires = list((manifest or {}).get("requires") or [])
            conflicts_with = list((manifest or {}).get("conflicts") or [])
            load_after = list((manifest or {}).get("load_after") or [])
            update_source = (manifest or {}).get("github") or (manifest or {}).get("update_source")
            records = [FileRecord(n, hashlib.sha256(z.read(x)).hexdigest()) for x, n in zip(files, names) if n not in {"mod.json", "manifest.json", "gta6-mod.json"}]
            return ModRecord(mod_id, name, version, archive.name, datetime.now(timezone.utc).isoformat(), records, requires, conflicts_with, load_after, update_source)

    def _inspect_directory(self, root: Path, archive_name: str) -> ModRecord:
        manifest = {}
        for candidate in ("mod.json", "manifest.json", "gta6-mod.json"):
            p = root / candidate
            if p.exists():
                manifest = json.loads(p.read_text(encoding="utf-8"))
                break
        files = [p for p in root.rglob("*") if p.is_file() and p.name not in {"mod.json", "manifest.json", "gta6-mod.json"}]
        records = [FileRecord(p.relative_to(root).as_posix(), sha256(p)) for p in files]
        return ModRecord(manifest.get("id", Path(archive_name).stem.lower().replace(" ", "-")), manifest.get("name", Path(archive_name).stem), str(manifest.get("version", "unknown")), archive_name, datetime.now(timezone.utc).isoformat(), records, list(manifest.get("requires", [])), list(manifest.get("conflicts", [])), list(manifest.get("load_after", [])), manifest.get("github") or manifest.get("update_source"))

    @staticmethod
    def _extract_external(archive: Path, destination: Path) -> None:
        for command in (("7z", "x", str(archive), f"-o{destination}", "-y"), ("7zz", "x", str(archive), f"-o{destination}", "-y"), ("bsdtar", "-xf", str(archive), "-C", str(destination))):
            try:
                subprocess.run(command, check=True, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
                return
            except (FileNotFoundError, subprocess.CalledProcessError):
                continue
        raise ValueError("Nie znaleziono 7-Zip/7zz/bsdtar do rozpakowania RAR.")

    def conflicts(self, record: ModRecord) -> list[dict]:
        result = []
        state = self.state()
        existing = {f["path"]: (m, f) for m in state["mods"] for f in m["files"]}
        for f in record.files:
            if f.path in existing:
                old, oldf = existing[f.path]
                if oldf["hash"] != f.hash:
                    result.append({"path": f.path, "existing_mod": old["name"], "new_mod": record.name, "type": "different-file"})
        for f in record.files:
            if Path(f.path).name.lower() in SINGLETON_NAMES:
                owners = [m["name"] for m in state["mods"] if any(Path(x["path"]).name.lower() == Path(f.path).name.lower() for x in m["files"])]
                if owners and record.name not in owners:
                    result.append({"path": f.path, "existing_mod": owners[0], "new_mod": record.name, "type": "singleton-runtime"})
        installed_ids = {m["mod_id"] for m in state["mods"]}
        for required in record.requires:
            if required not in installed_ids:
                result.append({"path": "<manifest>", "existing_mod": "", "new_mod": record.name, "type": f"missing-requirement:{required}"})
        for other in state["mods"]:
            if other["mod_id"] in record.conflicts_with or record.mod_id in other.get("conflicts_with", []):
                result.append({"path": "<manifest>", "existing_mod": other["name"], "new_mod": record.name, "type": "declared-incompatibility"})
        return result

    def install(self, archive: Path, force: bool = False) -> tuple[ModRecord, list[dict]]:
        record = self.inspect_archive(archive)
        conflicts = self.conflicts(record)
        if conflicts and not force:
            return record, conflicts
        timestamp = datetime.now(timezone.utc).strftime("%Y%m%d-%H%M%S")
        backup = self.backups / f"{timestamp}-{record.mod_id}"
        backup.mkdir(parents=True, exist_ok=True)
        if archive.suffix.lower() == ".rar":
            with tempfile.TemporaryDirectory() as temp:
                root = Path(temp)
                self._extract_external(archive, root)
                for f in record.files:
                    target = self.game / f.path
                    target.parent.mkdir(parents=True, exist_ok=True)
                    if target.exists():
                        old = backup / f.path
                        old.parent.mkdir(parents=True, exist_ok=True)
                        shutil.copy2(target, old)
                    source = root / f.path
                    if source.exists(): shutil.copy2(source, target)
        else:
            with zipfile.ZipFile(archive) as z:
                for f in record.files:
                    target = self.game / f.path
                    target.parent.mkdir(parents=True, exist_ok=True)
                    if target.exists():
                        old = backup / f.path
                        old.parent.mkdir(parents=True, exist_ok=True)
                        shutil.copy2(target, old)
                    with z.open(f.path) as src, target.open("wb") as dst:
                        shutil.copyfileobj(src, dst)
        data = self.state()
        data["mods"] = [m for m in data["mods"] if m["mod_id"] != record.mod_id]
        data["mods"].append(asdict(record))
        self.save(data)
        return record, conflicts

    def uninstall(self, mod_id: str) -> bool:
        data = self.state()
        found = next((m for m in data["mods"] if m["mod_id"] == mod_id), None)
        if not found:
            return False
        for f in found["files"]:
            target = self.game / f["path"]
            if target.exists() and sha256(target) == f["hash"]:
                target.unlink()
        data["mods"] = [m for m in data["mods"] if m["mod_id"] != mod_id]
        self.save(data)
        return True
