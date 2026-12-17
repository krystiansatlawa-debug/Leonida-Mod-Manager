# GTA VI Mod Manager

Mod manager for the VODKA/ScriptHook VI setup. It installs ZIP/RAR archives into isolated profiles, detects file collisions, keeps a manifest and supports rollback.

## Current status

The repository currently contains the portable core and CLI. It deliberately does not silently merge incompatible binaries: conflicts are reported with both mods, hashes and paths so a safe decision can be made.

## Usage

```bash
python -m gta6_mod_manager scan ./mods
python -m gta6_mod_manager install ./mods/The-Contractor.zip --profile default
python -m gta6_mod_manager list --profile default
python -m gta6_mod_manager uninstall the-contractor --profile default
```

The manager uses one canonical folder, `mods`, for every installed mod. With `--game-root E:/VODKA`, mods go into `E:/VODKA/.gta6mm/default/mods`.

## Safety model

- every install is staged before it touches the game directory;
- overwritten files are copied to a timestamped backup;
- exact duplicate files are accepted only when their SHA-256 is identical;
- different files at the same path are reported as a conflict;
- loader/runtime files are treated as singleton resources;
- uninstall removes only files still matching the installed hash.

## Roadmap

- Windows GUI and one-click game-root detection;
- ZIP/RAR importer;
- GitHub Releases update provider;
- compatibility rules for VISE, Open All Interiors, Contractor, Leonida Exchange, VICEHUSTLING and Fight Club VI;
- automatic test launch and log/crash analysis.
