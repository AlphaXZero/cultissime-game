# Rappels Rust

Une page au maximum, à relire en 2 minutes avant chaque séance.

## Commandes utiles

| Commande | Effet |
|---|---|
| `rustup update` | met Rust à jour |
| `rustc --version` | affiche la version installée |
| `rustc main.rs` | compile `main.rs` en un exécutable `main` |
| `./main` | lance l'exécutable `main` du dossier courant (`./` = « ici ») |
| `cargo new nom` | crée un projet dans le dossier `nom` |
| `cargo run` | compile si le code a changé, puis lance |
| `./target/debug/nom` | lance l'exécutable d'un projet Cargo, sans recompiler |
| `Ctrl+C` | arrête un programme bloqué |

## À ne pas oublier

- Le `!` de `println!` veut dire **macro**, pas « fonction native ». Beaucoup de fonctions natives n'ont pas de `!`.
