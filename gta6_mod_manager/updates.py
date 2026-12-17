from __future__ import annotations

import json
from urllib.request import Request, urlopen


def latest_release(repository: str) -> dict:
    owner, name = repository.removeprefix("https://github.com/").rstrip("/").split("/", 1)
    req = Request(f"https://api.github.com/repos/{owner}/{name}/releases/latest", headers={"Accept": "application/vnd.github+json", "User-Agent": "GTA-VI-Mod-Manager"})
    with urlopen(req, timeout=15) as response:
        return json.load(response)


def check_updates(mods: list[dict]) -> list[dict]:
    result = []
    for mod in mods:
        source = mod.get("update_source")
        if not source:
            continue
        try:
            release = latest_release(source)
            tag = release.get("tag_name", "")
            if tag and tag.lstrip("v") != str(mod.get("version", "")).lstrip("v"):
                result.append({"id": mod["mod_id"], "name": mod["name"], "current": mod.get("version"), "latest": tag, "url": release.get("html_url")})
        except Exception as exc:
            result.append({"id": mod["mod_id"], "name": mod["name"], "error": str(exc)})
    return result
