# Selected Mod Pack

This profile contains only the user's selected mods. It is designed for game build `1.0.2.1` and one active VISE runtime.

## Included

VISE, The Contractor, VICEHUSTLING, Leonida Exchange, Fishing Reimagined, Homestead, Fight Club VI, GoreVI and Open All Interiors.

## Installation policy

The manager keeps one profile and one canonical `mods` directory. `plugins` and `scripts` remain separate only when the loader requires those paths. Duplicate VISE, ScriptHook and nested `mods/mods` files are rejected before installation.

## Phone integration

Phone applications are registered by stable IDs. If two packages use the same ID, the manager assigns a deterministic namespaced ID and keeps both app tiles, notifications and save data. Binary plugins are never merged; they are checked for compatibility and loaded only once.

## Safety

Updates are staged, hashed and backed up. If the game crashes after an update, restore the previous profile before testing another change.
