# Backups
Native backup_mod command takes installation UUID, copies registered files including modified contents to app-local backups/UUID, verifies hashes and records original manifest and current hashes. Does not copy unregistered configuration, restore or automatically trigger before update yet. Close game before backup. No crash recovery or race-proof filesystem handles. Build/tests pending.
