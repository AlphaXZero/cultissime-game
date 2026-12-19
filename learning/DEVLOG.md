# Devlog : apprentissage de Rust

Seulement ce que j'ai compris et su réexpliquer. Le reste attend dans « À revoir ».

## À revoir

- **Macro ou fonction** (attendre d'en avoir utilisé davantage) : pourquoi Rust voit dès la compilation qu'il manque un argument dans `println!("{} et {}", "Rust")` ?
- **Shadowing et mémoire** (19 déc.) : un nouveau `let` crée une autre case ; l'ancienne est cachée, pas libérée, jusqu'à la fin de son bloc. Je pensais qu'elle était vidée et remplacée par un pointeur, puis qu'il ne restait qu'une case. Réexpliqué au 2e essai ; prévision ratée (j'ai changé ma bonne réponse) ; « refaire » donné à l'oral seulement. À finir au prochain échauffement (reporté le 19 déc., limite des 2 h atteinte) : faire compiler `let surligne = { let texte = String::from("  bonjour  "); texte.trim() };` (erreur E0597).

**Questions en attente** (à poser au début de la prochaine séance)

- Aucune.

**Croisé en passant** (vu une fois, pas encore étudié ni vérifié)

- `&&`, `||`, `!` : le `and`, `or` et `not` de Python. J'ai utilisé `&&` dans FizzBuzz. (17 déc.)
- `+=`, `*=` existent comme en Python ; `i++` n'existe pas. (17 déc.)
- `==` compare le contenu de deux textes, pas leur adresse comme en Java. (17 déc.)
- `format!` et `String` : pour fabriquer un texte avec `{vies}` dedans et le garder dans une variable. Semaine 2. (17 déc.)
- `&mut` : une fonction ne peut modifier ma variable que si c'est écrit à l'appel. Semaine 2. (17 déc.)
- `String` et `&str` : `trim()` renvoie une vue (`&str`) sur le texte, sans le copier. Semaine 2. (18 déc.)
- `{saisie:?}` affiche en mode debug (guillemets, `\n` visibles) ; `{total:.2}` arrondit à 2 décimales. (18 déc.)
- Redemander quand la saisie n'est pas un nombre : `expect` plante, il faudra `match`. Semaine 3. (18 déc.)
- Convention `use` : pour une fonction, importer le module parent (`io::stdin()`). (18 déc.)
- `const NOM: i32 = 30;` : valeur connue à la compilation (pas de hasard ni de saisie), type obligatoire, jamais `mut`, possible hors de `main`. Je l'ai trouvé seul pour le quiz. (19 déc.)
- `clone()` fabrique une copie du texte : utilisé une fois dans `tournoi`. Le mot `Copy` des messages d'erreur : jour 8. (19 déc.)
- Valeur en dur (*hardcoded*) : lui donner un nom quand elle revient à plusieurs endroits ou que son sens n'est pas évident. Le `5` écrit trois fois dans le quiz. (19 déc.)
- `trim()` renvoie un « surligné » qui emprunte (*borrow*) le texte : l'utiliser après que le `String` est libéré donne l'erreur E0597 *does not live long enough*. Semaine 2. (19 déc.)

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
Un nouveau `let` peut changer le type : `let reponse = reponse.trim();` (`String` puis `&str`). Une variable créée dans une boucle est détruite à chaque `}` : ce n'est pas du shadowing.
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
**Piège** : pour un dé, j'ai écrit `0..=6`, qui donne aussi 0. Vérifier les deux bouts d'un intervalle. Et `break` sort tout de suite : dans « Devine le nombre », un `break if ...` arrêtait le jeu au premier essai.

## 7. Lire le clavier et convertir en nombre (18 déc.)
**En bref** : on donne à `read_line` un `String` vide, en `mut` et prêté avec `&mut`, et il le remplit. On enlève le `\n` avec `trim()`, puis `parse()` convertit vers le type de la variable. `expect` arrête le programme si ça rate.
```rust
let mut saisie = String::new();
io::stdin().read_line(&mut saisie).expect("lecture impossible");
let nombre: i32 = saisie.trim().parse().expect("pas un nombre");
```
**Différence avec Python** : `input()` enlève le `\n` et `int("42\n")` marche. En Rust, il faut `trim()`.
**Piège** : j'attendais 84 en doublant `"42\n".parse()`, mais ça plante à cause du `\n`. Avec un seul `String` pour deux tours de boucle, j'ai pensé à « 58 » : `read_line` ajoute à la fin (`"5\n8\n"`), `trim` ne nettoie que les bouts, et ça plante. Un `String` neuf à chaque tour. Dans le quiz, j'ai comparé avec `"o\n"` pour faire court : `o ` ou Entrée sous Windows (`\r\n`) arrêtaient le jeu. Toujours `trim()` avant de comparer.

## 8. Ajouter une crate (18 déc.)
**En bref** : `cargo add rand` l'ajoute dans `Cargo.toml`, comme `uv add`, et Cargo compile aussi ses dépendances. On l'utilise directement par son nom ; `use` ne sert qu'à raccourcir un chemin, il peut choisir plusieurs éléments ou renommer.
```rust
use rand::random_range;   // aussi : use rand::{a, b}; ou use rand as r;
let de = random_range(1..=6);
```
**Différence avec Python** : sans `import`, rien n'est utilisable ; en Rust, `use` est optionnel. J'avais écrit `use rand;`, que Clippy signale comme inutile.

## 9. Ownership et move (19 déc.)
**En bref** : chaque valeur a un seul propriétaire. Un move, c'est changer le propriétaire : `let b = a;` ou passer `a` à une fonction. `a` devient invalide (rien n'est effacé ni copié). Le dernier propriétaire libère la valeur à son `}`, sauf s'il la redonne.
```rust
for i in 1..=3 {
    gamer = inscrire(gamer, i);   // donne, puis récupère dans la même variable
}
let badge_ada = badge(gamer.clone());   // la copie est consommée, gamer garde l'original
```
**Différence avec Python** : `b = a` met deux étiquettes sur le même objet, libéré quand plus personne ne l'utilise. Rust veut un seul propriétaire et le vérifie à la compilation.
**Piège** : dans `crier`, j'ai cru que le texte renvoyé était celui reçu : `to_uppercase()` en fabrique un nouveau, et le reçu est libéré au `}` de la fonction. Dans `tournoi`, `let gamer = inscrire(gamer, i);` redéclarait dans la boucle : la variable mourait au `}` du tour, et au tour 2 l'ancienne ne possédait plus rien (E0382, *moved in previous iteration of loop*). Il fallait réassigner, avec `mut`.
