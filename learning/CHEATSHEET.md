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
| `cargo clippy` | donne des conseils sur le code |
| `cargo add rand` | ajoute la crate `rand` dans `Cargo.toml` |
| `Ctrl+C` | arrête un programme bloqué |

## À ne pas oublier

- Le `!` de `println!` veut dire **macro**, pas « fonction native ». Beaucoup de fonctions natives n'ont pas de `!`.
- `score = 20;` **réassigne** (il faut `mut`). `let score = 20;` crée une **nouvelle** variable qui cache l'ancienne (shadowing). Dans un bloc aussi : se demander « y a-t-il un `let` ? »
- Shadowing : l'ancienne variable est **cachée, pas libérée**. Elle vit jusqu'au `}` de son bloc.
- `mut` permet de changer la valeur, **jamais le type**.
- `7 / 2` donne `3` : entier / entier = entier. On ne mélange pas entier et float : `7.0 / 2.0`.
- Dernière ligne d'un bloc **sans `;`** = valeur renvoyée. **Avec `;`**, elle est jetée.
- `x + 1;` ne modifie pas `x`. Lire les avertissements, ils signalent ce genre d'oubli.
- `let x = if ... { } else { };` : **chaque chemin** donne une valeur du même type. Sans `else`, le chemin caché vaut `()`.
- `read_line` **garde le `\n`** et **ajoute** à la fin du `String` : `trim()` avant `parse()` **et avant de comparer**, et un `String` neuf à chaque tour de boucle.
- `const` : valeur connue **à la compilation**. Un `let` sans `mut` ne change pas non plus, mais sa valeur peut venir du programme qui tourne.
- Un intervalle : vérifier **les deux bouts**. Un dé, c'est `1..=6`.
- `use` ne sert qu'à **raccourcir** un chemin : une crate de `Cargo.toml` s'utilise sans `use`.
- Move : `let b = a;` ou `f(a)` **donne** la valeur, `a` devient invalide. Seul le **dernier propriétaire** la libère, à son `}`.
- Une fonction peut renvoyer **une autre valeur** que celle reçue (`to_uppercase()` en fabrique une neuve) : la reçue est libérée à la fin de la fonction.
- Récupérer une valeur dans une boucle : `x = f(x);` avec `mut`. Un `let x = f(x);` meurt au `}` du tour.
