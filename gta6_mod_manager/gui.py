from pathlib import Path
import tkinter as tk
from tkinter import filedialog, messagebox, ttk
from .core import ModManager
from .updates import check_updates

class App(tk.Tk):
    def __init__(self):
        super().__init__(); self.title("Vice City Mod Manager"); self.geometry("760x480")
        self.root = tk.StringVar(); self.status = tk.StringVar(value="Wybierz folder gry")
        top = ttk.Frame(self, padding=12); top.pack(fill="x")
        ttk.Label(top, text="Folder gry:").pack(side="left")
        ttk.Entry(top, textvariable=self.root).pack(side="left", fill="x", expand=True, padx=8)
        ttk.Button(top, text="Wybierz", command=self.choose).pack(side="left")
        bar = ttk.Frame(self, padding=(12, 0)); bar.pack(fill="x")
        ttk.Button(bar, text="Instaluj archiwum", command=self.install).pack(side="left")
        ttk.Button(bar, text="Sprawdź aktualizacje", command=self.updates).pack(side="left", padx=8)
        ttk.Button(bar, text="Odśwież", command=self.refresh).pack(side="left")
        self.list = tk.Listbox(self); self.list.pack(fill="both", expand=True, padx=12, pady=12)
        ttk.Label(self, textvariable=self.status, padding=8).pack(fill="x")
    def manager(self):
        if not self.root.get(): raise ValueError("Najpierw wybierz folder gry")
        return ModManager(Path(self.root.get()) / ".gta6mm" / "default")
    def choose(self):
        p = filedialog.askdirectory()
        if p: self.root.set(p); self.refresh()
    def refresh(self):
        self.list.delete(0, tk.END)
        try:
            for m in self.manager().state()["mods"]: self.list.insert(tk.END, f"{m['name']}  {m['version']}")
            self.status.set("Gotowe — wszystkie mody są w jednym folderze mods")
        except ValueError as e: self.status.set(str(e))
    def install(self):
        try:
            p = filedialog.askopenfilename(filetypes=[("Mod archives", "*.zip *.rar"), ("All files", "*.*")])
            if not p: return
            r, conflicts = self.manager().install(Path(p))
            if conflicts: messagebox.showwarning("Konflikt", "\n".join(f"{c['type']}: {c['path']}" for c in conflicts)); return
            self.refresh(); messagebox.showinfo("Zainstalowano", f"{r.name} {r.version}")
        except Exception as e: messagebox.showerror("Błąd instalacji", str(e))
    def updates(self):
        try:
            items = check_updates(self.manager().state()["mods"])
            messagebox.showinfo("Aktualizacje", "\n".join(f"{x['name']}: {x.get('current')} → {x.get('latest', x.get('error'))}" for x in items) or "Brak nowych aktualizacji.")
        except Exception as e: messagebox.showerror("Błąd", str(e))

if __name__ == "__main__": App().mainloop()
