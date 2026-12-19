# Aktualizacje Leonida Mod Manager

Aplikacja sprawdza aktualizacje przy starcie i co godzinę. Domyślnie instaluje
podpisaną aktualizację po zakończeniu bieżącej operacji modów. Opcję można wyłączyć
w ustawieniach. Ręczny przycisk aktualizacji pojawia się po wykryciu nowej wersji.
Wersja developerska i build bez klucza publicznego nie uruchamiają instalacji.

## Jednorazowe przygotowanie repozytorium

1. W `app` uruchom `npm ci`, następnie:

   ```powershell
   npm run tauri -- signer generate -w "$env:USERPROFILE\.tauri\leonida.key"
   ```

2. Zachowaj plik prywatny i jego hasło w bezpiecznym miejscu. Nie dodawaj go do Git.
3. W GitHub → Settings → Secrets and variables → Actions ustaw:
   - zmienną `LEONIDA_UPDATER_PUBLIC_KEY`: zawartość pliku `.pub`;
   - sekret `TAURI_SIGNING_PRIVATE_KEY`: zawartość pliku prywatnego;
   - sekret `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`: jego hasło (jeżeli ustawiono).
4. Zwiększ wersję w `app/package.json`, `app/src-tauri/Cargo.toml` i
   `app/src-tauri/tauri.conf.json`. Dodaj tag `launcher-v0.10.0` dla wersji 0.10.0.
5. Workflow tworzy szkic wydania z instalatorem NSIS, podpisem i `latest.json`.
   Przetestuj instalator na Windows i opublikuj szkic. Od tego momentu endpoint
   `releases/latest/download/latest.json` dostarcza aktualizację aplikacji.

Pierwszy instalator trzeba zainstalować ręcznie: stare pliki EXE nie zawierają
nowego mechanizmu. Nie zmieniaj identyfikatora `com.vice.modmanager`: zachowuje
istniejące dane i rejestr modów. Klucz publiczny jest wbudowany przy kompilacji.
Nie należy zmieniać pary kluczy bez planu migracji już zainstalowanych aplikacji.

Dokumentacja: https://v2.tauri.app/plugin/updater/
