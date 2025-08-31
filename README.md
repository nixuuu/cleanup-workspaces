cleanup-workspaces

Proste CLI w Rust do czyszczenia środowiska programistycznego – usuwa pliki nieśledzone przez Git. Domyślnie działa w trybie dry‑run (nic nie usuwa), wyświetla tylko listę kandydatów do usunięcia.

Uwaga: narzędzie obsługuje obecnie tylko repozytoria Git.

Instalacja

- Wymagany jest Rust (cargo). Zbuduj i uruchom lokalnie:

```
cargo build --release
./target/release/cleanup-workspaces --help
```

Użycie

```
cleanup-workspaces [PATH] [opcje]

Argumenty:
  PATH         ścieżka wewnątrz repo (domyślnie ".").
               Jeśli PATH nie jest repozytorium, narzędzie przeskanuje
               ten katalog rekursywnie w poszukiwaniu zagnieżdżonych repo
               Git i oczyści każde z nich.

Opcje:
  -y, --yes    usuń pliki (bez tego tylko dry‑run)
      --untracked  uwzględnij także pliki nieśledzone (domyślnie tylko ignorowane)
  -i, --interactive  interfejs TUI do wyboru repozytoriów; Enter usuwa wybrane, Esc anuluje
  -q, --quiet  mniej logów (tylko podsumowanie)
  -h, --help   pomoc
  -V, --version wersja
```

Przykłady

- Pokaż, co zostałoby usunięte w bieżącym repo (domyślnie tylko ignorowane pliki):

```
cleanup-workspaces
```

- Usuń ignorowane pliki:

```
cleanup-workspaces --yes
```

- Dodaj także pliki nieśledzone (obok ignorowanych):

```
cleanup-workspaces --untracked --yes
```

- Wskaż podkatalog wewnątrz repo:

```
cleanup-workspaces path/to/subdir --yes
```

- Przeskanuj katalog zawierający wiele repozytoriów i pokaż kandydatów (dry‑run):

```
cleanup-workspaces /path/to/workspaces
```

- Jak wyżej, ale usuń pliki:

```
cleanup-workspaces /path/to/workspaces --yes
```

Tryb interaktywny

- Uruchom interfejs TUI, aby wybrać repozytoria do wyczyszczenia (posortowane malejąco wg rozmiaru do odzyskania):

```
cleanup-workspaces -i [PATH]
```

- Sterowanie: strzałki góra/dół = nawigacja, spacja = zaznacz/odznacz, a = zaznacz wszystkie, n = odznacz wszystkie, Enter = potwierdź i usuń zaznaczone, Esc = anuluj (nic nie usuwa).

- Flaga `--yes` jest ignorowana w trybie interaktywnym. Usuwanie następuje po wciśnięciu Enter w TUI. Wyjście klawiszem Esc kończy program kodem 0 bez zmian.

Bezpieczeństwo

- Domyślnie uruchamiane w trybie dry‑run.
- Nigdy nie dotyka katalogu `.git/`.
- Działa tylko w repozytoriach z katalogiem roboczym (nie bare).
