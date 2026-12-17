from PyInstaller.utils.hooks import collect_submodules
hiddenimports = collect_submodules('gta6_mod_manager')
a = Analysis(['gta6_mod_manager/__main__.py'], pathex=['.'], binaries=[], datas=[], hiddenimports=hiddenimports, hookspath=[], hooksconfig={}, runtime_hooks=[], excludes=[], noarchive=False)
pyz = PYZ(a.pure)
exe = EXE(pyz, a.scripts, a.binaries, a.datas, [], name='ViceCityModManager', console=False)
