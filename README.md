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
  PATH         ścieżka wewnątrz repo (domyślnie ".")

Opcje:
  -y, --yes    usuń pliki (bez tego tylko dry‑run)
      --ignored  uwzględnij także pliki ignorowane (.gitignore)
  -q, --quiet  mniej logów (tylko podsumowanie)
  -h, --help   pomoc
  -V, --version wersja
```

Przykłady

- Pokaż, co zostałoby usunięte w bieżącym repo (bez plików ignorowanych):

```
cleanup-workspaces
```

- Usuń nieśledzone pliki (bez ignorowanych):

```
cleanup-workspaces --yes
```

- Usuń także pliki ignorowane (np. artefakty buildów):

```
cleanup-workspaces --ignored --yes
```

- Wskaż podkatalog wewnątrz repo:

```
cleanup-workspaces path/to/subdir --yes
```

Bezpieczeństwo

- Domyślnie uruchamiane w trybie dry‑run.
- Nigdy nie dotyka katalogu `.git/`.
- Działa tylko w repozytoriach z katalogiem roboczym (nie bare).

