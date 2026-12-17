# Devlog : apprentissage de Rust

Seulement ce que j'ai compris et su réexpliquer. Le reste attend dans « À revoir ».

## À revoir

- **Immutable par défaut** : donner un exemple concret de bug que ça évite.
- **Macro ou fonction** (attendre d'en avoir utilisé davantage) : pourquoi Rust voit dès la compilation qu'il manque un argument dans `println!("{} et {}", "Rust")` ?

**Questions en attente** (à poser au début de la prochaine séance)

- **FizzBuzz** : pourquoi mon code compile alors qu'il n'y a pas de `;` après les `println!` et qu'il y en a un après la dernière `}` ? (17 déc.)

**Croisé en passant** (vu une fois, pas encore étudié ni vérifié)

- `&&`, `||`, `!` : le `and`, `or` et `not` de Python. J'ai utilisé `&&` dans FizzBuzz. (17 déc.)
- `+=`, `*=` existent comme en Python ; `i++` n'existe pas. (17 déc.)
- `==` compare le contenu de deux textes, pas leur adresse comme en Java. (17 déc.)
- `format!` et `String` : pour fabriquer un texte avec `{vies}` dedans et le garder dans une variable. Semaine 2. (17 déc.)
- `&mut` : une fonction ne peut modifier ma variable que si c'est écrit à l'appel. Semaine 2. (17 déc.)

---

## 1. `rustc` et `cargo` (15 déc.)
**En bref** : `rustc` compile le code en un exécutable. `cargo` est un outil comme `uv` : il gère le projet et appelle `rustc` si quelque chose a changé, puis lance le programme.
```bash
cargo run                     # recompile si besoin, puis lance
./target/debug/carte_visite   # lance l'exécutable déjà compilé, sans recompiler
```
**Différence avec Python** : une erreur de compilation empêche tout le programme de démarrer ; Python exécute les lignes jusqu'à l'erreur.
**Piège** : dans `cargo run -v`, je croyais que le premier `Running` cherchait les dépendances. C'est Cargo qui lance `rustc`.

## 2. Variables : `let`, `mut`, shadowing (16 déc.)
**En bref** : une variable est immutable par défaut, donc je suis sûr que sa valeur n'a pas changé 75 lignes plus loin. `mut` permet de la réassigner ; un nouveau `let` crée une autre variable du même nom.
```rust
let mut niveau = 1;
{
    niveau = 5;       // modifie la variable extérieure
    let niveau = 10;  // nouvelle variable, oubliée à la fin du bloc
}                     // ici, niveau vaut 5
```
**Piège** : je pensais que `niveau = 5` dans le bloc ne changeait pas la variable extérieure. Sans `let`, si.

## 3. Types et conversions (16 déc.)
**En bref** : le type est fixé à la compilation et Rust ne convertit jamais tout seul. Pas d'opération entre `i32` et `u32`, ni entre entier et float : on choisit le même type partout, ou on convertit avec `as`.
```rust
let a = 7 / 2;              // 3
let b = 7 as f64 / 2.0;     // 3.5 : convertir avant de diviser
```
**Différence avec Python** : `7 / 2` y donne toujours un float.
**Piège** : j'attendais 3.5 pour `7 / 2`. Deux entiers donnent un entier.

## 4. Fonctions et valeur renvoyée (16 déc.)
**En bref** : le dernier bout de code d'un bloc, s'il n'a pas de `;`, est la valeur renvoyée. `return` sert surtout à sortir plus tôt. Les types des paramètres et du retour sont obligatoires.
```rust
fn c_to_f(c: f64) -> f64 {
    (c * 1.8) + 32.0    // pas de ; donc renvoyé
}
```
**Différence avec Python** : sans `return`, Python renvoie `None`. Et Rust sépare les instructions avec `;`, pas avec les retours à la ligne.
**Piège** : je pensais que `x * 2` sans `return` ne compilait pas, et que `x * 2;` compilait. C'est l'inverse.

## 5. `if` (17 déc.)
**En bref** : la condition doit être un `bool`, sans parenthèses, avec des accolades obligatoires. Un `if` peut donner une valeur ; toutes les branches doivent alors être du même type.
```rust
let statut = if vies > 0 { "en vie" } else { "game over" };
if vies == 0 { println!("Game over"); }   // pas rangé dans une variable : else inutile
```
**Différence avec Python** : rien n'est converti en `bool`. `if vies` ne compile pas, on écrit `if vies > 0`.
**Piège** : je croyais que `if vies > 0 { vies } else { "Game over" }` compilait, et que `let bonus = if score > 100 { 50 };` donnait 50. Chaque chemin doit donner le même type, et sans `else` le chemin caché vaut `()`.

## 6. Boucles : `for`, `while`, `loop` (17 déc.)
**En bref** : `for` quand on sait combien de fois, `while` pour s'arrêter quand une condition devient fausse, `loop` avec un `break` pour sortir au milieu et garder une valeur.
```rust
for n in 1..=5 { total += n; }   // 1 à 5 ; 1..5 s'arrête à 4
let resultat = loop {
    mise *= 2;
    if mise > 100 { break mise; }   // la valeur du break devient celle de la boucle
};
```
**Différence avec Python** : `loop` est le `while True:` de Python, mais il peut renvoyer une valeur. `1..5` correspond à `range(1, 5)`.
