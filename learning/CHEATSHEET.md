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

- `score = 20;` **réassigne** (il faut `mut`). `let score = 20;` crée une **nouvelle** variable qui cache l'ancienne (shadowing), **sans la libérer** : elle vit jusqu'au `}` de son bloc. Un `let`, une case.
- Dernière ligne d'un bloc **sans `;`** = valeur renvoyée. **Avec `;`**, elle est jetée.
- `let x = if ... { } else { };` : **chaque chemin** donne une valeur du même type. Sans `else`, le chemin caché vaut `()`.
- `read_line` **garde le `\n`** et **ajoute** à la fin du `String` : `trim()` avant `parse()` **et avant de comparer**, et un `String` neuf à chaque tour de boucle.
- Un intervalle ou une comparaison : vérifier **les deux bouts**. Un dé, c'est `1..=6` ; « atteint 30 », c'est `>= 30`. Pour un tableau : `0..t.len()`, pas un nombre en dur.
- `use` ne sert qu'à **raccourcir** un chemin : une crate de `Cargo.toml` s'utilise sans `use`.
- Move : `let b = a;` ou `f(a)` **donne** la valeur, `a` devient invalide. Seul le **dernier propriétaire** la libère, à son `}`.
- Une fonction peut renvoyer **une autre valeur** que celle reçue (`to_uppercase()` en fabrique une neuve) : la reçue est libérée à la fin de la fonction.
- Récupérer une valeur dans une boucle : `x = f(x);` avec `mut`. Un `let x = f(x);` meurt au `}` du tour.
- Move ou copie ? Se demander **« possède-t-il quelque chose ailleurs ? »** Oui (`String`, `Vec`) : move. Non (nombres, `bool`, `char`, `&str`, tableau de nombres) : copie. **Sauf une struct** : jamais `Copy` toute seule, il faut `#[derive(Clone, Copy)]`.
- `.clone()` seulement si je **donne** la valeur **et** que j'ai encore besoin de l'original. Un clone qui fait taire E0382 cache souvent un bug.
- Un `&str` (ce que renvoie `trim()`) est un **lien** : il doit servir **avant** que son `String` soit libéré (E0597).
- `&x` : lien **lecteur**. `&mut x` : lien **éditeur**, à 3 endroits : `let mut x`, le type `&mut String`, l'appel `&mut x`.
- À un moment donné : **plusieurs `&` ou un seul `&mut`**, jamais les deux. Un prêt dure jusqu'à sa **dernière utilisation**.
- Une référence n'est pas « libérée » : **le prêt se termine**. Seul un propriétaire libère.
- Une slice `&s[0..3]` est un **lien** dont les bornes comptent des **octets** : une borne au milieu d'un `é` compile, mais **panique**. `s[i]` n'existe pas : `s.as_bytes()[i]`.
- Paramètre texte qu'on lit seulement : **`&str`**, qui accepte un `&String`, un `"texte"` et une slice.
- Modifier un champ, ou appeler une méthode `&mut self` : la **variable** doit être `let mut`, même si aucun `&mut` n'est écrit à l'appel.
- Struct : dans la **définition**, `champ: Type` ; dans une **instance**, `champ: valeur`. Tous les champs sont obligatoires.
- Avant d'appeler une méthode, lire son `self` : `&self` lit, `&mut self` modifie, `self` prend l'instance (inutilisable après).
