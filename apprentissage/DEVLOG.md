# Devlog : apprentissage de Rust

Seulement ce que j'ai compris et su réexpliquer. Le reste attend dans « À revoir ».

## À revoir

- **Macro ou fonction** : pourquoi Rust voit dès la compilation qu'il manque un argument dans `println!("{} et {}", "Rust")` ?

---

## 1. `rustc` et `cargo` (15 déc.)
**En bref** : `rustc` compile le code en un exécutable. `cargo` est un outil comme `uv` : il gère le projet et appelle `rustc` si quelque chose a changé, puis lance le programme.
```bash
cargo run                     # recompile si besoin, puis lance
./target/debug/carte_visite   # lance l'exécutable déjà compilé, sans recompiler
```
**Différence avec Python** : une erreur de compilation empêche tout le programme de démarrer ; Python exécute les lignes jusqu'à l'erreur.
**Piège** : dans `cargo run -v`, je croyais que le premier `Running` cherchait les dépendances. C'est Cargo qui lance `rustc`.
