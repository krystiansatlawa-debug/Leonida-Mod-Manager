$ErrorActionPreference = "Stop"
python -m pip install --upgrade pyinstaller
pyinstaller --noconfirm --clean --windowed --name ViceCityModManager gta6_mod_manager/__main__.py
Write-Host "Gotowe: dist/ViceCityModManager/ViceCityModManager.exe"
