// The native Tauri updater verifies signatures before it can install anything.
export class LauncherUpdates {
  constructor({info, check, changed = () => {}}) {
    this.info = info; this.check = check; this.changed = changed;
    this.busy = false; this.update = null; this.state = {status: 'idle', version: '', latest: '', message: ''};
  }
  publish(patch) { Object.assign(this.state, patch); this.changed({...this.state}); }
  async scan() {
    if (this.busy) return;
    this.busy = true;
    this.publish({status: 'checking', message: 'Sprawdzanie aktualizacji launchera…'});
    try {
      const info = await this.info();
      this.publish({version: info.version});
      if (!info.configured) {
        this.publish({status: 'unconfigured', message: 'Automatyczne aktualizacje będą dostępne po skonfigurowaniu podpisanych wydań.'});
        return;
      }
      const update = await this.check({timeout: 15000});
      await this.update?.close();
      this.update = update;
      this.publish(update ? {status: 'available', latest: update.version, message: 'Dostępna wersja '+update.version} : {status: 'current', latest: '', message: 'Masz najnowszą wersję launchera.'});
    } catch (e) { this.publish({status: 'error', message: 'Nie udało się sprawdzić aktualizacji. '+String(e)}); }
    finally { this.busy = false; }
  }
  async install() {
    if (this.busy || !this.update) return;
    this.busy = true;
    this.publish({status: 'installing', message: 'Pobieranie aktualizacji launchera…'});
    let received = 0, total = null;
    try {
      await this.update.downloadAndInstall(event => {
        if (event.event === 'Started') total = event.data.contentLength;
        if (event.event === 'Progress') received += event.data.chunkLength;
        this.publish({received, total});
      });
      this.publish({status: 'installed', message: 'Aktualizacja zainstalowana. Uruchom launcher ponownie, jeśli instalator tego nie zrobił.'});
    } catch (e) { this.publish({status: 'error', message: 'Nie zainstalowano aktualizacji. '+String(e)}); }
    finally { this.busy = false; }
  }
  async close() { await this.update?.close(); this.update = null; }
}
