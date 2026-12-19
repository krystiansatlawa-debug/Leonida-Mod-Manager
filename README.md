# Leonida Mod Manager

Polski menedżer modów do **GTA VI pod VODKA**. Wyszukuj mody, instaluj wymagane
zależności i sprawdzaj aktualizacje w jednym, prostym interfejsie.

## Co oferuje

- **Odkrywaj** — wspólny katalog GitHub, GitLab, GTA HUB i linków odnalezionych
  na obsługiwanych portalach. Ten sam oryginalny projekt jest łączony w jeden wpis;
  projekty różnych autorów nie są scalane wyłącznie na podstawie podobnej nazwy.
- **Opisy po polsku** — opisy podstawowych loaderów i automatyczne tłumaczenie
  krótkich angielskich opisów autorów z pamięcią lokalną. Przy niedostępnym tłumaczeniu
  aplikacja nie wymyśla funkcji moda.
- **Instalacja z zależnościami** — VISE, ScriptHook VI lub ViceHook przed modem,
  zgodnie z opisem instalacji. Zapamiętane zależności nie są pobierane ponownie.
- **Moje mody** — lista instalacji, skanowanie istniejących folderów VODKA,
  sprawdzanie nowych wersji, aktualizacja pojedyncza i „Aktualizuj wszystkie”.
- **Proste powiadomienia** — przyciski aktualizacji pojawiają się po wykryciu nowej
  wersji, a diagnostyka i naprawa przy błędzie.
- **Diagnostyka** — odczyt logów VISE, ViceHook i ScriptHook, kontrola własności
  i integralności plików. Naprawa brakujących plików z tej samej oryginalnej paczki;
  zmienione pliki użytkownika pozostają nietknięte.
- **Kopie zapasowe** — przed aktualizacją, wyłączaniem i przywracaniem wersji.
- **Aktualizacje aplikacji** — standardowy updater Tauri z weryfikacją podpisów;
  wymaga jednorazowego przygotowania kluczy i publikacji pierwszego wydania.

## Obsługa

1. W **Ustawieniach** wskaż folder zawierający `vodka.exe` lub jego nadrzędny folder
   z podkatalogiem `bin`. To folder programu VODKA, nie folder plików gry.
2. Wyszukaj mod lub wklej adres jego projektu GitHub.
3. Kliknij **Zainstaluj**. Jeżeli autor nie opisał zależności, wybierz wymagany loader
   na podstawie jego instrukcji. Wybór zostanie zapamiętany.
4. W **Moje mody** możesz sprawdzić aktualizacje albo wyszukać mody dodane ręcznie.

Przed instalacją, aktualizacją, wyłączeniem lub naprawą zamknij grę.

## Gdzie trafiają pliki

| Rodzaj | Ścieżka względem folderu `vodka.exe` |
| --- | --- |
| Mody natywne VODKA / ViceHook | `mods/` |
| Wtyczki VISE | `plugins/` |
| Skrypty Luau VISE | `scripts/` |
| Wtyczki ScriptHook VI w układzie mods-folder | `mods/shvi/plugins/` |

Paczka z własnymi folderami zachowuje swój układ. Obsługiwane są paczki ZIP;
archiwa z nieznanym układem, konfliktem lub niepotwierdzonym loaderem są blokowane.
Nie instalujemy wszystkich loaderów jednocześnie „na wszelki wypadek”.

## Dla autorów modów: instalacja jednym kliknięciem

Dodaj `leonida.mod.json` w katalogu głównym repozytorium, w tagu wydania:

```json
{
  "schema": 1,
  "layout": "vise-script",
  "requires": [
    { "framework": "vise", "minimum": "0.5.0" }
  ]
}
```

Układy: `archive`, `native`, `vicehook-plugin`, `vise-plugin`, `vise-script`, `shvi-plugin`.
Zależności: `vise`, `scripthook`, `vicehook`. Wskazane minimum jest porównywane
z rozpoznaną zainstalowaną wersją; brakująca zależność jest pobierana z jej
oryginalnego stabilnego wydania. Nie rozpoznajemy wymagań dowolnego moda wyłącznie
po nazwie pliku. Wieloznaczne paczki wymagają wyboru właściwego ZIP.

## Uruchomienie i testy

Windows: Node.js 22, Rust stable, Visual Studio Build Tools (C++), WebView2.

```powershell
cd app
npm ci
npm run tauri -- dev
```

Testy JavaScript: `npm test` w `app`.
Testy Rust: `cargo test --manifest-path app/src-tauri/Cargo.toml` z głównego katalogu.
Python CLI pozostaje w `gta6_mod_manager`; testy: `python -m pytest -q` (wymagany pakiet `pytest`).

[Przygotowanie aktualizacji launchera](app/docs/LAUNCHER-UPDATES.md)

## Obecne ograniczenia

- Żaden katalog nie obejmuje dosłownie wszystkich stron w internecie. Portale
  bez API, z logowaniem albo dynamiczną zawartością mogą wymagać importu linku.
- Instalacja i aktualizacja automatyczna korzystają obecnie z oryginalnych paczek
  GitHub Releases. GitLab i GTA HUB są dodatkowymi źródłami wyszukiwania.
- Najnowsza wersja oznacza stabilne wydanie ze źródła autora. Przy niedostępnym API
  lub nieporównywalnych oznaczeniach wersja nie jest zgadywana.
- Skan ręcznie dodanych modów nie ustala automatycznie ich źródeł i wersji.
  Takie pozycje nie są automatycznie aktualizowane ani usuwane.
- Automatyczna aktualizacja moda wymaga zgodnego zestawu plików. Zmiana układu,
  zmienione pliki i konflikty loaderów wymagają analizy; kopie są zachowywane.
- Analiza logów wskazuje możliwe przyczyny. Nie gwarantuje naprawienia każdego błędu
  gry ani zgodności dowolnych modów.
- Tłumaczenia krótkich opisów korzystają z MyMemory (limit usługi, źródło en→pl).
- Zgodność całej aplikacji z działającą grą wymaga testów na Windows/VODKA.

Źródła reguł instalacji: [VODKA](https://github.com/skuza-oss/vodka),
[VISE](https://github.com/letilav0/VISE/blob/main/docs/getting-started.md),
[ScriptHook VI](https://github.com/modpapi/scripthook-vi),
[ViceHook](https://github.com/0x000NULL/vicehook).
