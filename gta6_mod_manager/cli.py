import argparse
from pathlib import Path
from .core import ModManager
from .updates import check_updates


def main():
    p = argparse.ArgumentParser(prog="gta6mm")
    p.add_argument("--profile", default="default")
    p.add_argument("--game-root", type=Path, default=None)
    sub = p.add_subparsers(dest="command", required=True)
    s = sub.add_parser("scan"); s.add_argument("folder", type=Path)
    i = sub.add_parser("install"); i.add_argument("archive", type=Path); i.add_argument("--force", action="store_true")
    sub.add_parser("list")
    sub.add_parser("conflicts")
    u = sub.add_parser("uninstall"); u.add_argument("mod_id")
    sub.add_parser("updates")
    sub.add_parser("gui")
    a = p.parse_args()
    profile = (a.game_root / ".gta6mm" / a.profile) if a.game_root else Path("profiles") / a.profile
    mm = ModManager(profile)
    if a.command == "gui":
        from .gui import App
        App().mainloop()
        return
    if a.command == "scan":
        for x in sorted(a.folder.glob("*.zip")):
            try:
                r = mm.inspect_archive(x); print(f"{r.mod_id}: {r.name} {r.version} ({len(r.files)} files)")
            except Exception as e: print(f"{x.name}: ERROR: {e}")
    elif a.command == "install":
        r, conflicts = mm.install(a.archive, a.force)
        if conflicts and not a.force:
            print("CONFLICTS — nic nie zostało zmienione:")
            for c in conflicts: print(f"- {c['type']}: {c['path']} ({c['existing_mod']} vs {c['new_mod']})")
            raise SystemExit(2)
        print(f"Installed {r.name} {r.version}")
    elif a.command == "list":
        for m in mm.state()["mods"]: print(f"{m['mod_id']}: {m['name']} {m['version']}")
    elif a.command == "conflicts":
        print("Use install <archive> to evaluate conflicts before changing the profile.")
    elif a.command == "uninstall":
        print("Removed" if mm.uninstall(a.mod_id) else "Not installed")
    elif a.command == "updates":
        for item in check_updates(mm.state()["mods"]):
            if "error" in item: print(f"{item['name']}: ERROR {item['error']}")
            else: print(f"{item['name']}: {item['current']} -> {item['latest']} {item['url']}")


if __name__ == "__main__": main()
