# Devlog : apprentissage de Rust

Seulement ce que j'ai compris et su réexpliquer. Le reste attend dans « À revoir ».

## À revoir

- Ce que prend un `match` ou un `if let` : raté au petit test, puis deux fois de suite (« `order` est move dans le match »), et réparé seul dans `parcel`. À reprévoir à froid, avec et sans `&`. (1er janv.)
- Composition et paire `characteristics()` / `characteristics_mut()` : écrites dans `arena` avec de l'aide, pas encore réexpliquées ni prévues. (1er janv.)
- `map_err` et `Box<dyn Error>` : « pas sûr de tout comprendre », à revoir tranquillement, un seul à la fois. `errors6` passe maintenant (4 tests sur 4), mais la solution m'avait été donnée : refaire un `map_err` seul, sur un autre exemple. (31 déc.)

**Questions en attente** (à poser au début de la prochaine séance)

- Aucune.

**Croisé en passant** (vu une fois, pas encore étudié ni vérifié)

- `&&`, `||`, `!` : le `and`, `or` et `not` de Python. J'ai utilisé `&&` dans FizzBuzz. (17 déc.)
- `+=`, `*=` existent comme en Python ; `i++` n'existe pas. (17 déc.)
- `==` compare le contenu de deux textes, pas leur adresse comme en Java. (17 déc.)
- `format!` et `String` : pour fabriquer un texte avec `{vies}` dedans et le garder dans une variable. Utilisé dans `fiche_joueur` (20 déc.). (17 déc.)
- `&mut` : une fonction ne peut modifier ma variable que si c'est écrit à l'appel. Semaine 2. (17 déc.)
- `{saisie:?}` affiche en mode debug (guillemets, `\n` visibles) ; `{total:.2}` arrondit à 2 décimales. (18 déc.)
- Redemander quand la saisie n'est pas un nombre : `expect` plante. `match` sur le `Result` de `parse()` est étudié (section 22), il reste à le mettre dans une boucle de saisie. (18 et 27 déc.)
- Convention `use` : pour une fonction, importer le module parent (`io::stdin()`). Un trait, une struct ou un enum s'importe directement (`use action::Action;`). Ma question. (18 déc., 1er janv.)
- `const NOM: i32 = 30;` : valeur connue à la compilation (pas de hasard ni de saisie), type obligatoire, jamais `mut`, possible hors de `main`. Je l'ai trouvé seul pour le quiz. (19 déc.)
- Valeur en dur (*hardcoded*) : lui donner un nom quand elle revient à plusieurs endroits ou que son sens n'est pas évident. Le `5` écrit trois fois dans le quiz. (19 déc.)
- `trim()` renvoie un `&str`, un lien vers une partie du `String`, sans copie. Le lien doit servir avant que le `String` soit libéré, sinon E0597 *does not live long enough*. Compris le 20 déc. en lisant les flèches du message ; deux corrections : copier (`String::from(texte.trim())`) ou garder le `String` vivant. Emprunts : jour 9. (18-20 déc.)
- Tableau : `[12, 15, 9]` ou `[valeur; nombre]`, nombre connu à la compilation. `t.len()`, `t[i]` avec un indice `usize` qui part de 0, pas d'indice négatif. (20 déc.)
- `Vec::from(a)` : une liste à partir d'un tableau (comme `list(a)`) ; `vec![a]` donne une liste d'un seul élément, le tableau entier. (20 déc.)
- Un type commence par une majuscule (`Vec`), une variable est en minuscules (`vec`), la macro a un `!` (`vec!`). (20 déc.)
- `println!("{}", manche + 1)` : une expression après la virgule ; entre les accolades, un nom seulement. (20 déc.)
- Clippy `needless_range_loop` : `for i in 0..t.len()` avec `t[i]` ; il propose `.enumerate()`, semaine 5. (20 déc.)
- Macro : remplacée par du code pendant la compilation. `println!` lit `"{} et {}"`, compte les `{}` et voit qu'il manque un argument ; une fonction ne reçoit ses valeurs qu'à l'exécution. (20 déc.)
- `texte.push_str(" *")` ajoute à la fin d'un `String` (le `+=` de Python) ; il attend un `&str`, d'où `push_str(&format!(...))`. (20 déc.)
- `"texte".to_string()` comme `String::from`. (20 déc.)
- Paramètre `_journal` : « je ne m'en sers pas exprès ». Une fonction qui prend la valeur sans rien en faire la libère : c'est `drop(x)`. (20 déc.)
- Clippy `ptr_arg` : propose `&str` au lieu de `&String` en paramètre. Compris au jour 10, voir la section 12. (20 déc.)
- Tuple : `let j = ("Ada", 12);`, `j.0` pour lire (pas de crochets), `let (pseudo, score) = j;` pour déballer. Modifiable avec `mut`, contrairement à Python, mais jamais sa taille ni ses types. `&j.1` donne un `&i32`, qu'on ne peut pas comparer à `2` (E0277). (21 déc.)
- Panic : le programme s'arrête pendant l'exécution, comme une exception non attrapée en Python, mais sans `try/except`. `expect` en provoque une. (21 déc.)
- Slice d'un tableau : `&notes[1..3]`, de type `&[i32]` ; ici les indices comptent des éléments. (21 déc.)
- `texte.as_bytes()` : les mêmes octets, lisibles un par un (`&[u8]`, sans copie) ; `b' '` est la valeur de l'octet d'un espace. (21 déc.)
- Un octet d'un `é` ne peut pas valoir `a` ou un espace : `é` donne `[195, 169]`, tous deux à 128 ou plus, alors que `b'a'` vaut 97 et `b' '` 32 (tout caractère sans accent est sous 128). (21 déc.)
- `(0..n).rev()` parcourt à l'envers ; `&s[i..]` va jusqu'à la fin, `&s[..i]` part du début (`s[i:]`, `s[:i]`). (21 déc.)
- Court-circuit : dans `a || b`, si `a` est vrai, `b` n'est jamais lu. `fifi.is_empty() || fifi[0] == b'.'` ne panique pas sur `""` ; dans l'autre ordre, si. (21 déc.)
- `u8` qui dépasse 255 : panic avec `cargo run` (*attempt to add with overflow*), repart à 0 en `--release` (250 + 10 donne 4). Pareil par en dessous : un solde `u32` à 100 moins 150, *attempt to subtract with overflow* ; il faut vérifier avant de retirer. (21 déc.)
- `let nom = ada.pseudo;` ne move que ce champ : `ada.score` reste lisible. Une méthode `self`, elle, prend toute l'instance. (21 déc.)
- `{:.2}` : 2 chiffres après la virgule sur un nombre, mais 2 caractères au maximum sur un texte (« Ticket de Go »). `{:x}` : hexadécimal. (21 déc.)
- Vus dans RL `07` : struct tuple `struct Rgb(u8, u8, u8);` (`vert.1`), unit struct `struct Vide;`, `..ada` pour reprendre les autres champs (moved s'ils ne sont pas `Copy`), raccourci `Joueur { pseudo, score }`. (21 déc.)
- `#[derive(Debug)]` permet `{:?}` ; `{}` sur une struct demande le trait `Display`, semaine 4. (21 déc.)
- Plusieurs liens lecteurs en même temps sur la même valeur : `r.peut_contenir(&r)` compile. (21 déc.)
- `String::from("{oui}")` garde les accolades : seules les macros (avec `!`) lisent les `{}`. `String::from` pour un texte fixe, `format!` pour insérer une valeur ; `format!` sans valeur : Clippy `useless_format`. (21 déc.)
- Renvoyer un `&str` vers un texte fabriqué dans la fonction (`&format!(...)`) : E0515, son propriétaire meurt au `}`. Possible si le texte existe déjà ailleurs : `fn nom(&self) -> &str { &self.nom }`. `String` ou `&str`, c'est propriétaire ou lien, pas modifiable ou non. (22 déc.)
- Séparer « demander » (`peut_retirer(&self)`) et « faire » (`retirer`) : mon idée, une vraie règle de conception. « Faire et signaler » (`if !ada.retirer(500)`) existe aussi, `Result` en semaine 4. L'important : la règle écrite une seule fois. (22 déc.)

- Un enum de messages sert quand celui qui demande l'action (clavier, réseau) ne peut pas appeler mes méthodes : il envoie une donnée, traitée par un seul `match`. Ce sera le cœur des messages de Cultissime. (22 déc.)
- `use crate::DeliveryStatus::{Kitchen, OnRoad, Delivered};` permet d'écrire `Kitchen` sans préfixe. Sans lui, `Kitchen =>` serait un nom de variable qui attrape tout : E0170. (22 déc.)
- Une méthode `as_...` promet un lien vers ce qui existe déjà (`as_str`, `as_bytes`) ; si elle fabrique un `String`, un autre nom (`label`). `to_string` est en pratique celui du trait `Display`. (22 déc.)
- Clippy `manual_map` : `Some(n) => Some(n), None => None` ouvre le colis pour le refaire pareil ; `self.rating` suffit (un `Option<u8>` est `Copy`). `.map(|n| ...)` : closures, semaine 5. (22 déc.)
- `match` sur un texte : `"o" => ...`, et `_` pour tout le reste, obligatoire car il existe une infinité de textes. À éviter sur mes propres enums : un nouveau variant y tomberait en silence. (23 déc.)
- `for code in codes` parcourt directement un tableau, sans indice ; `continue` passe au tour suivant, comme en Python. (23 déc.)
- `let n = if let Some(n) = note { n } else { 0 };` : ici le `else` donne une valeur. Clippy propose `.unwrap_or_default()`, semaine 4. (23 déc.)
- `liste.last()` : le dernier élément, dans un `Option`. Le min et le max existent aussi, avec les itérateurs, semaine 5. (23 déc.)
- Pas de ternaire en Rust : `let s = if a { x } else { y };`. (23 déc.)
- Un `u8` à la place d'un `u32` n'a rien économisé dans `Quest` : 32 octets dans les deux cas, car Rust arrondit la taille d'une struct. Utile dans une grande liste de nombres. (23 déc.)
- `(0..=5).contains(&note)` : `contains` demande un `&u8` parce qu'elle lit seulement. Lien lecteur : *shared reference* (partagé : plusieurs à la fois, donc personne ne modifie) ; lien éditeur : *mutable reference*. (22 déc.)
- `.into()` convertit vers le type attendu, comme `.parse()`, mais seulement quand ça ne peut pas rater : `u8` vers `u32` oui, `"42"` vers `u32` non. `.to_owned()` : une copie que je possède. (24 déc.)
- `"_".repeat(5)` : le `"_" * 5` de Python. `String::with_capacity(5)` est vide, avec de la place réservée. `texte.replace("chat", "chien")` fabrique un nouveau `String`. (24 déc.)
- Une règle va dans le type qui possède les données dont elle a besoin : `QuestLog` trouve la quête, `Quest` avance, `QuestStatus` donne son texte (`label`). J'avais mis la recherche dans `Quest`, qui ne connaît pas la liste. (24 déc.)
- Traiter le cas « terminé » au début de la fonction, avec `return` : le `println!` est déplacé, pas ajouté, et un `if` imbriqué disparaît. (24 déc.)
- `u8` qui déborde : la panic arrive pendant l'addition, donc vérifier le total après coup (`a + b <= 255`) ne sert à rien. `saturating_add` bloque au maximum du type (bien pour une quête : 255 ou 280, elle est finie) ; il **donne** le résultat sans modifier la variable : `self.life = self.life.saturating_sub(damage);` (oublié deux fois dans `arena`, sans aucun avertissement la seconde, 1er janv.), `checked_add` donne un `Option` (bien pour de l'argent : refuser le dépôt), `as u16` avant d'additionner donne le total exact. Se demander : « si ça dépasse, le nombre exact compte-t-il ? » (25 déc.)
- `texte.split_whitespace()` : les mots un par un, le `split()` de Python. `texte.lines()` : ligne par ligne ; `ligne.split(',')` : les morceaux entre les virgules. (25 déc.)
- `entry` renvoie un enum, `Entry`, avec les variants `Occupied` et `Vacant`. Un enum peut être une clé avec `#[derive(Hash, PartialEq, Eq)]`. (25 déc.)
- `.or_default()` : comme `.or_insert(0)` pour un nombre, sans rien entre les parenthèses. `map.values()` : seulement les valeurs, trouvé seul dans `contacts`. (26 déc.)
- `item: impl Named + Priced` : `item` doit avoir signé les deux traits. (31 déc.)
- `Box<dyn Error>` en type d'erreur : « n'importe quelle erreur », quand deux `?` en donnent deux types différents. `errors5` réussi. (31 déc.)
- `.map_err(f)` : transforme l'erreur avec la fonction `f`, sans toucher au `Ok`. On donne la fonction elle-même, sans `()`, comme `key=len` en Python. (31 déc.)
- `Vec` d'enum : chaque élément est un seul cas parmi une liste fermée, par exemple l'historique d'un chat (un message **ou** une arrivée). (26 déc.)
- Une information écrite deux fois (le nom dans la clé et dans `Contact`) peut finir par se contredire. Ma question. Ici il le fallait, car `contact.label()` affiche le nom. (26 déc.)
- Une fonction fait ce que dit son nom : « ça me semble bizarre que `read_order` fasse autre chose que read ». Une erreur « impossible » (`DevError`) veut souvent dire qu'une vérification est faite loin de l'endroit où on utilise son résultat. Pour moi, vérifier le stock n'est pas de la lecture, mais vérifier que le nom est à la carte, si : ça se défend, au prix de chercher le produit deux fois. (27 déc.)
- `parse::<u32>()` : le type visé écrit dans l'appel, quand il n'y a pas de `let x: u32`. (27 déc.)
- `insert` d'une `HashMap` renvoie l'**ancienne** valeur dans un `Option` : `None` pour une clé neuve. Mon `.expect("Le produit existe déjà")` aurait planté dès le premier produit. (27 déc.)
- Un nombre comme `5` prend le type que le contexte demande, `i32` si rien ne le décide : dans `Some(5)` comparé à un `Option<u16>`, c'est déjà un `u16`, donc `5 as u16` est en trop. (26 déc.)
- `assert_eq!(a, b)` panique si les deux valeurs sont différentes ; deux types différents sont refusés à la compilation. Tests : semaine 5. (26 déc.)
- Un module dans son fichier : `mod door;` dans `main.rs`, le contenu dans `src/door.rs`, sans accolades autour. Fait dans `escape`, à réexpliquer. (28 déc.)
- `mod door;` écrit dans `house.rs` cherche `src/house/door.rs`, pas `src/door.rs` (E0583). Ma question. (28 déc.)
- `crate::` : en partant de la racine du projet. `self::` : en partant du module où je suis, rien à voir avec le `self` d'une méthode. (28 déc.)
- `private` en Java protège la classe ; en Rust, privé veut dire « réservé au module » : deux structs du même fichier voient leurs fields. (28 déc.)
- Quel fichier pour quel type ? Un fichier par **chose** (`door.rs`), pas par moment (`setup.rs`, `play.rs`) : sinon il faut rendre les fields `pub`. Un type utilisé par un seul autre reste à côté de lui, un type utilisé par plusieurs va dans son fichier. (28 déc.)
- Pas de paramètre optionnel ni de valeur par défaut : un `Option`, et `None` ou `Some(17)` à l'appel. (28 déc.)
- Un `impl` se met sur l'enum entier, jamais sur un seul variant. Si un variant a beaucoup de règles, il peut contenir une struct, qui a son `impl`. Ma question. (28 déc.)
---
- `-> Self` : le type de l'`impl`, écrit en court (`Setting<T>` dans `impl<T> Setting<T>`). Jamais obligatoire. (29 déc.)
- Pour un générique, Rust fabrique à la compilation une version de la méthode par type utilisé. Pas de `match` sur un type : `match` trie des valeurs. (29 déc.)
- `T` ne peut être ni comparé (`self.value > 50`, E0369) ni copié (`self.value = self.default`, E0507), car ce serait impossible pour certains types. Il faudra les traits, prochaine séance. (29 déc.)
- `&'static str` : un lien valable pendant tout le programme. Un texte entre guillemets (`"***"`) est rangé dans le programme lui-même, donc on peut toujours le renvoyer. Ma question. (31 déc.)
- `ligne.split_once(": ")` : coupe en deux au premier séparateur, `Option<(&str, &str)>`. `trim()` se fait sur chaque morceau, **après** la coupe et **avant** `is_empty()` : dans `"ada : salut"`, l'espace gênante est au milieu de la ligne. (31 déc.)
- `let best;` : une variable créée sans valeur, remplie plus tard. (31 déc.)
- `drop(line)` pendant qu'un lien sert encore : E0505, *cannot move out of `line` because it is borrowed*. (31 déc.)
- `opt.is_some()` : `true` si c'est un `Some`. (1er janv.)
- `target: &mut impl Fighter` : tout type qui a signé le trait, avec le droit de le modifier. (1er janv.)
- Un `&` en trop (`show(&song)` quand `song` est déjà un lien) compile, et Clippy le signale ; un `&` oublié est refusé (E0308). La souris sur un nom dans VS Code montre son type. (1er janv.)
- Composition : Rust n'a pas d'héritage. Au lieu de « `Hero` **est** un combattant de base », « `Hero` **a** des caractéristiques » : une struct rangée dans un field, partagée par `Hero` et `Monster`. But : une règle (`change_life`) écrite une seule fois. Étudiée dans `arena`, à vérifier. (1er janv.)
- Une méthode qui donne un lien lecteur ne permet pas de modifier : il en faut deux, comme `get` et `get_mut`. Dans `self.characteristics_mut().life = …`, à gauche, le field à modifier, pas la struct entière. (1er janv.)
- « Une classe, un fichier » est une règle de Java : en Rust, un fichier regroupe ce qui va ensemble, et un programme de 60 lignes peut rester dans un seul. Ma question. (31 déc.)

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
Un nouveau `let` peut changer le type : `let reponse = reponse.trim();` (`String` puis `&str`). L'ancienne case est cachée, pas libérée, jusqu'au `}` : c'est pour ça que ce `&str` reste valable. Un `let`, une case. Une variable créée dans une boucle est détruite à chaque `}` : ce n'est pas du shadowing.
**Piège** : je pensais que `niveau = 5` dans le bloc ne changeait pas la variable extérieure. Sans `let`, si. Et le 19 déc., que l'ancienne case était vidée : trois `let`, ce sont trois cases en même temps (compris le 20 déc.).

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
**Piège** : pour un dé, j'ai écrit `0..=6`, qui donne aussi 0. Vérifier les deux bouts d'un intervalle. Et `break` sort tout de suite : dans « Devine le nombre », un `break if ...` arrêtait le jeu au premier essai. Dans `fiche_joueur`, `0..3` en dur pour un tableau (une 4e manche aurait été ignorée) : `0..points.len()`. Et `score > 30` pour « atteint 30 » : `>=`.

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

## 10. `Copy` et `clone()` (20 déc.)
**En bref** : avec mes mots, `i32`, `f64`, `bool`, `char` et `&str` sont copiés, un `String` est moved. La règle : une valeur qui possède quelque chose ailleurs en mémoire (le texte d'un `String`, les éléments d'un `Vec`) est moved ; sinon elle est `Copy`, donc copiée. Un `&str` est un lien qui ne possède rien. `.clone()` quand je dois donner une valeur et que j'ai encore besoin de l'original. Un `.clone()` qui fait seulement taire E0382 peut cacher un bug : la modification se fait sur la copie, sans aucun avertissement.
```rust
let bonus = doubler(score);         // i32 copié : score reste utilisable
let v = Vec::from(notes);           // tableau de nombres copié : notes aussi
let vec1 = fill_vec(vec0.clone());  // vec0 sert encore ensuite
fn ajouter_badge(mut pseudo: String) -> String   // mut sur un paramètre
```
**Différence avec Python** : `b = a` ne copie jamais. `.clone()` ressemble à `copy.deepcopy(a)`, mais en Rust chaque copie se voit dans le code.
**Piège** : j'ai cru que `doubler(score)` movait un `i32`, et qu'un `&str` était moved comme un `String`.

## 11. Emprunts : `&` et `&mut` (20 déc.)
**En bref** : `&x` prête un lien lecteur : la fonction lit, le propriétaire ne change pas, rien à rendre ; à la fin, le prêt se termine. `&mut x` prête un lien éditeur, écrit à trois endroits : `let mut`, le type `&mut String`, l'appel. Règles : jamais un lien éditeur et des liens lecteurs en même temps, jamais plusieurs éditeurs. Un prêt dure jusqu'à sa dernière utilisation. Le type d'un paramètre est une promesse : `String`, « après moi c'est fini » ; `&String`, « je regarde ». Avec mes mots (22 déc.) : `mut c: Compte`, on reçoit un compte (un don) et on peut le modifier, la modification reste chez la fonction ; `c: &mut Compte`, on reçoit un lien éditeur, elle arrive chez l'appelant. `mut` va sur la case où la modification a lieu.
```rust
let stylo = &mut journal;
noter(stylo, "Jean a mangé une pomme");
println!("{}", taille(&journal));   // ok : stylo ne sert plus
noter(&mut journal, "Salomon...");  // nouveau prêt direct
```
**Différence avec Python** : une fonction reçoit toujours une référence et peut modifier une liste sans que ça se voie ; en Rust, on choisit à l'appel et `&mut` se voit.
**Piège** : j'ai cru qu'un `&` permettait d'écrire, comme un pointeur en C (c'est l'inverse), qu'on pouvait encore prêter après un move, et que deux `&mut` en même temps marchaient. Pour « avant / après », j'ai prévu le résultat de Python : Rust refuse (E0502), il faut `.clone()`. Et j'ai dit deux fois qu'une référence est « libérée ». Le 21 déc., j'ai cru que `r.agrandir_comme(&r)` (`&mut self`) compilait « parce qu'on donne un lien éditeur » : `self` et `autre` sont deux liens sur `r` en même temps (E0502 ; deux `&mut`, E0499). Et j'ai dit « on rend l'emprunt » pour un don redonné avec `c`.

## 12. Slices, `&str` et `String` (21 déc.)
**En bref** : avec mes mots, une slice est une partie d'un `String` ; c'est un `&str`, un lien qui ne copie rien, et ses bornes comptent des octets. Une borne au milieu d'un caractère (`é` = 2 octets) compile, mais panique au lancement. Un `str` ne s'indexe qu'avec un intervalle : pour lire l'octet `i`, `texte.as_bytes()[i]`. Pour un paramètre qui lit seulement du texte, je prends `&str` : il accepte un `&String`, un `"texte"` et une slice.
```rust
let oui = phrase.as_bytes();
for i in 0..phrase.len() {
    if oui[i] == b' ' { return &phrase[0..i]; }   // coupe avant un espace : jamais dans un é
}
```
**Différence avec Python** : `phrase[0:7]` copie et compte des caractères ; `&phrase[0..7]` est un lien et compte des octets.
**Piège** : `&phrase[0..6]` pour `Bonjour` (il faut `0..7`). Pour `&"Café crème"[0..4]`, j'hésitais entre « ne compile pas », « un truc bizarre » et `Caf` : c'est une panic. J'ai cru qu'on pouvait faire `push_str` pendant qu'une slice sert encore, comme une copie en Python (E0502). `phrase[i]` sur un `&str` : E0277. Et j'ai oublié d'appeler `premier_mot` sur le `String` : `println!` l'affichait entier.

## 13. Structs et méthodes (21 déc.)
**En bref** : avec mes mots, `&self` quand la méthode lit seulement, `&mut self` pour lui donner le droit de modifier (la variable doit alors être `let mut`), `self` pour que l'objet soit moved : on ne peut plus s'en servir après. Une instance est gelée par défaut, `let mut` dégèle tous ses champs d'un coup. Une struct n'est jamais `Copy` toute seule, même avec seulement des nombres : `#[derive(Clone, Copy)]`, possible si tous ses champs le sont. Pas de constructeur : une fonction `new` sans `self`, appelée avec `::`.
```rust
fn carre(cote: u32) -> Self { Self { largeur: cote, hauteur: cote } }   // Rectangle::carre(20)
fn peut_contenir(&self, autre: &Rectangle) -> bool { self.largeur >= autre.largeur && self.hauteur >= autre.hauteur }
fn agrandir(&mut self, n: u32) { self.largeur *= n; self.hauteur *= n; }
fn payer(self) -> String { format!("Ticket de {}", self.client) }   // commande inutilisable après
```
**Différence avec Python** : `self` s'écrit aussi, mais le `&` dit comment la méthode reçoit l'objet. Avec un point (`ada.gagner(10)`), Rust ajoute lui-même le `&` ou le `&mut`.
**Piège** : j'ai cru que `j.score += 10` marchait sans `mut` (« la taille ne change pas »), puis qu'un appel de méthode `&mut self` aussi : deux fois sans `let mut`. J'ai dit que `Point { x: i32, y: i32 }` était moved « parce qu'il peut grandir » : il lui manque `derive(Copy)`. `{:.2}` recopié sur un texte l'a coupé. `peut_contenir` avec deux nombres au lieu d'un `&Rectangle`. Le 22 déc., `virer` recopiait la vérification de `retirer` avec `>= autre.solde` au lieu de `>= montant` : invisible avec mes valeurs, et en `i32` le solde passait en négatif sans bruit. Corrigé en réutilisant `retirer`, avec un `u32`.

## 14. Enums et `match` (22-23 déc.)
**En bref** : avec mes mots, un enum évite les fautes de frappe, et toute valeur hors de la liste est refusée ; si on ajoute un variant, chaque `match` qui ne le traite pas ne compile plus (ce n'est pas une panic). Un `==` (avec `#[derive(PartialEq)]`) ne pose qu'une question : un nouveau variant y passe en silence. Un variant peut porter ses données, rangées dans l'état lui-même. Les sortir suit la règle habituelle : `Copy` (un `u32`), copiées ; un `String`, moved, donc interdit derrière `&self` (E0507) : j'écris `match &self.status`.
```rust
enum DeliveryStatus { Kitchen, OnRoad { delivery_man: String }, Delivered }
match self.delivery_status {
    Kitchen | OnRoad { .. } => false,                    // | : plusieurs variants ; .. : fields ignorés
    Delivered => { self.rating = Some(note); true }      // plusieurs lignes : des accolades
}
```
**Différence avec Python** : le `match` de Python ne dit rien si aucun `case` ne correspond, et `etat = "bloque"` accepte n'importe quel texte.
**Piège** : j'ai cru que `self.etat == Etat::Bloque` compilait sans `derive(PartialEq)` (E0369), et qu'ajouter `Suspendu` casserait aussi le `==` : il passe en silence. Dans `compte_etat`, `!= Etat::Bloque` laissait retirer un compte clôturé, et mon `match` finissait par `;` : sa valeur était jetée. Dans `noter`, `OnRoad { delivery_man: String::new }` : à gauche de `=>`, on sort les valeurs, on n'en donne pas. Le 23 déc., j'ai prévu 80 pour un `match` dont l'arm `None` était un `println!` : tous les arms doivent donner le même type (E0308). Et dans `parking`, j'ai gardé un field `plate` à côté du variant, en `Option` puis en `String` : toujours vide, jamais lu. Pour ajouter `Modulo` à `calculator`, j'ai oublié `parse_operator` : son `match` porte sur un texte, avec `_`, donc `%` restait « inconnu ». Seul indice : l'avertissement *variant is never constructed*.

## 15. `Option` : pas de `null` (22 déc.)
**En bref** : avec mes mots, en Python `moyenne(300, 3)` renvoie un `int` et `moyenne(0, 0)` un `None` ; en Rust, c'est toujours un `Option<u32>`, qu'il faut ouvrir avec un `match` qui fait quelque chose dans les deux cas. « Peut-être rien » est écrit dans le type : on ne peut pas l'oublier.
```rust
match moyenne(300, 3) {
    Some(m) => println!("{}", m + 1),   // à gauche, Some(m) ouvre le colis
    None => println!("Aucun dépôt"),
}
```
**Différence avec Python** : `None` peut se glisser dans n'importe quelle variable ; un `Option<u32>` n'est jamais un `u32`.
**Piège** : j'ai cru que `moyenne(300, 3) + 1` donnait 101 (E0369 : on n'ajoute rien à un colis). Puis `Some(0)` au départ pour « aucun retrait » : le `0` déguisé, et Léo affichait « Dernier retrait : 0 € ». Et `Some(delivery_man)` dans un `format!` emballait au lieu d'ouvrir.

## 16. `if let` et `let...else` (23 déc.)
**En bref** : avec mes mots, `if let` fait « un truc dans un cas, et on s'en fout qu'il y ait d'autres cas » : un nouveau variant y passe en silence, alors que `match` ne compile plus. C'est un vrai `let` : la forme à gauche, la valeur à droite. `let...else` ouvre la valeur pour toute la suite de la fonction ; son `else` doit partir (`return`, `continue`, `break`).
```rust
if let DownloadStatus::InProgress { .. } = self.download_status { /* seul cas utile */ }
let Some(n) = discount(code) else {
    println!("Code inconnu");
    return;               // sans lui : E0308, does not diverge
};                        // ici, n existe
```
**Différence avec Python** : `if note is None: return` ; un `return` oublié y passe inaperçu.
**Piège** : j'ai cru qu'un `else` sans `return` compilait et risquait une panic, que `else { 0 }` donnait 0 à `n`, et que `continue` ne compilait pas. `0` est la valeur du bloc, `return 0;` quitte toute la fonction, même ce qui suit la boucle. Débloqué en partant du `match` : l'arm `None` devient le `else`.

## 17. `Vec` : les listes (23 déc.)
**En bref** : une liste qui peut grandir, avec des éléments du même type. Avec mes mots : `for x in liste`, on perd la liste après ; `for x in &liste`, `x` est seulement lu ; `for x in &mut liste`, `x` est un `&mut i32`, il faut `*` pour accéder à sa valeur et la modifier. Un indice est un `usize`. `liste[i]` panique s'il n'existe pas, `liste.get(i)` et `liste.get_mut(i)` donnent un `Option`. En paramètre : `&[i32]` pour lire, `&mut [i32]` pour modifier les éléments.
```rust
for i in li { *i += num; }              // li: &mut [i32]
self.quests.push(Quest { title: String::from(title), status: QuestStatus::ToBegin });
let Some(quest) = self.quests.get_mut(index) else { return; };   // quest : lien dans la liste
```
**Différence avec Python** : `for s in scores: s += 1` n'y change pas la liste, et `for` n'y prend jamais la liste.
**Piège** : j'ai cru que `scores.len()` marchait après `for score in scores` (E0382, moved dans la boucle). J'ai écrit `for i in &mut li` alors que `li` était déjà un `&mut` : `&mut &mut Vec<i32>` ne se parcourt pas (E0277). `let winner = players[0];` sur des `String` : E0507, `&players[0]`, `.clone()` ou `.remove(0)`. Et dans `stats`, un `else if` entre max et min : sur une liste croissante, le min n'était jamais lu et restait à 1000. Prévu juste le 26 déc. : `liste.remove(i)` dans `for i in 0..liste.len()` panique, car la fin de l'intervalle est calculée une seule fois.

## 18. Textes : octets, caractères et `.chars()` (24 déc.)
**En bref** : avec mes mots, `É` est sur 2 octets, donc Rust refuse `name[0]` à la compilation : il ne veut pas couper un caractère en 2. `.len()` compte des octets, `.chars().count()` des caractères. `.chars()` est un marque-page dans le texte : ce qu'il reste à lire raccourcit à chaque `.next()`, qui donne un `Option<char>` ; le texte, lui, ne change pas. Un `char` fait 4 octets, mais 1 à 4 dans un texte.
```rust
let mut letters = self.current_guess.chars();   // mut : le marque-page avance
let Some(c) = letters.next() else { return; };  // None si le texte est fini
masked.push(c);                                 // push : un char ; push_str : un &str
```
**Différence avec Python** : `len("Élodie")` y donne 6 et `name[0]` marche. `.chars()` et `.next()` ressemblent à `iter(name)` et `next(letters)`.
**Piège** : j'ai cru que `.next()` sortait la lettre du texte. Dans `hangman`, `secret.len()` affichait « 6 lettres » pour « forêt » ; retombé dedans dans `chat_log` (le message le plus long), corrigé seul en voyant le mauvais résultat (31 déc.). Et je comparais l'affichage avant et après au lieu de demander « la lettre est-elle dans le mot ? » : `o` proposé deux fois coûtait une vie.

## 19. `HashMap` : une clé, une valeur (25 déc.)
**En bref** : le `dict` de Python. Avec mes mots, `insert` remplace la valeur si la clé existe déjà, `or_insert` garde l'ancienne. `or_insert` renvoie un `&mut` vers la valeur, donc il faut `*` pour y accéder ; sur une struct, le `.` suit déjà le lien (`team.goals_scored += 2`). `insert` garde la clé, donc il veut un `String` ; pour chercher, un `&str` suffit. `.get()` donne un `Option`, `map["Zoé"]` panique si la clé manque.
```rust
let count = self.word_count.entry(String::from(word)).or_insert(0);   // 0 : point de départ
*count += 1;                                                          // toujours exécuté
for (word, count) in &self.word_count { println!("{word} : {count}"); }
```
**Différence avec Python** : une `HashMap` n'a pas d'ordre, l'affichage change d'un lancement à l'autre ; toutes les clés ont le même type, toutes les valeurs aussi.
**Piège** : dans `stock`, `or_insert(add_amount)` puis `+= add_amount` comptait la première livraison deux fois. J'ai cru que `lives += 1` marchait avec `lives` un `&mut u32` (E0368), et que deux `entry` à la suite compilaient : deux `&mut` sur la même map (E0499), il faut finir avec le premier avant de demander le second. Et `most_frequent` renvoyait `""` pour un compteur vide : encore un « aucun » déguisé, `Option<&str>`. Le 26 déc., `let Some(name) = self.contacts.get_mut(name)` redéclarait `name`, devenu un `&mut Contact` : `remove(name)` cherchait avec un contact (`Hash` *is not satisfied*). `.remove(cle)` donne déjà un `Option`, un seul `match` suffit. Et `find` promettait `Option<Contact>`, un don, d'où mes essais de `clone` : pour prêter, `Option<&Contact>`.

## 20. Choisir entre `Vec`, `HashMap` et struct (26 déc.)
**En bref** : deux questions séparées. Comment décrire **un** élément ? Une struct, s'il a plusieurs infos. Comment ranger **tous** les éléments ? Avec mes mots : « ordre => `Vec` ». Une `HashMap` demande deux choses : je cherche par une clé unique, et l'ordre ne compte pas.
```rust
players: Vec<Player>,                  // quiz : affichés dans l'ordre d'arrivée
contacts: HashMap<String, Contact>,    // répertoire : cherchés par nom, sans ordre
grades: Vec<u32>,                      // ni ordre ni clé : un Vec aussi
```
**Différence avec Python** : une liste de `dict` y est courante ; en Rust, un `dict` qui a toujours les mêmes clés devient une struct, et une faute sur le nom d'un field est refusée à la compilation.
**Piège** : pour le quiz, j'ai commencé avec un `Vec<HashMap<String, i32>>` : plus de place pour les bonnes réponses. « C'est nul et complexe », une `HashMap` n'est pas faite pour décrire une seule chose. Et pour `contacts`, j'ai choisi `Vec` « parce qu'il y a 3 infos » : c'est la raison de prendre une struct.

## 21. Ouvrir un `Option` en pratique : `unwrap`, `unwrap_or`, `while let` (26 déc.)
**En bref** : `unwrap()` et `expect("…")` ouvrent le colis et arrêtent tout le programme si c'est `None`. `unwrap_or(0)` donne une valeur de remplacement, du même type, seulement si elle a le bon sens : `0` veut dire « pas de remise », mais avec mes mots, pour une note, « aucun défaut en int n'est bien ». Dans un test, la panic est mieux : on veut être prévenu. `while let` : tant que ça donne un `Some`, continue.
```rust
let price = 100 - discount("ETE").unwrap_or(0);          // 100
while let Some(weapon) = self.weapons.pop() { /* … */ }  // pop : le dernier, dans un Option
match &self.current_weapon { Some(w) => w.damage, None => 1 };   // & : lire sans prendre
```
**Différence avec Python** : `unwrap_or` ressemble à `d.get(cle, 0)`. `[].pop()` y lève une `IndexError`, ici c'est `None`.
Un `Option` dans un `Option` : avec mes mots, sur une pile de copies, `None` veut dire « il n'y a plus de copie », et `Some(None)` « il y a une copie blanche ». (27 déc.)
**Piège** : j'ai cru que `expect("pas un nombre")` mettait ce texte à la place de la valeur : il plante avec ce message. `unwrap_or(0)` sur un restaurant jamais noté affichait « 0/5 ». J'ai cru que `match winner { Some(Player { name, score }) => … }` laissait `winner` utilisable : `name` est un `String`, donc moved (E0382, *partially moved*). Et j'ai mis le `&` dans `Some(&p)` : il va sur la valeur donnée, `match &winner`. Le 1er janv., j'ai cru que `match order` prenait toujours tout : ce sont les noms sortis qui prennent, field par field. Avec `&order`, comme dans `for x in &liste`, tout ce qui sort est un lien. Le 27 déc., pour une quantité absente, j'ai essayé `let q = words.next() else { Some(1) };` : le `else` d'un `let...else` doit partir. C'était `unwrap_or("1")`, un texte, car `next()` donne un `&str`.

## 22. `Result` : un échec avec sa raison (27 déc.)
**En bref** : un enum comme `Option`, mais les deux variants contiennent quelque chose : `Ok(valeur)` ou `Err(raison)`. On l'ouvre avec un `match`. `parse()` en renvoie un depuis le début, c'est `expect` qui plantait. La raison peut être un enum à moi : chaque variant porte la donnée utile à son message.
```rust
let Ok(qty) = text.parse::<u32>() else {
    return Err(OrderError::QuantityError { n: String::from(text) });   // mon erreur à la place
};
// et dans message(), un arm du match :
OrderError::InsufficientStockError { n } => format!("stock insuffisant, reste {n}"),
```
**Différence avec Python** : une exception ne se voit pas dans la signature ; ici, « peut rater » est écrit dans le type de retour, et on ne peut pas utiliser la valeur sans ouvrir le colis.
**Piège** : `Err(ParseIntError)` : E0423, c'est un type, pas une valeur. La vraie erreur existe déjà, dans le `Err` renvoyé par `parse()` : `Err(er) => return Err(er)`.

## 23. `?` : passer l'erreur à celui qui appelle (27 déc.)
**En bref** : avec mes mots, « ça met ce qu'il y a dans le `Result`, et sinon ça renvoie l'erreur ». C'est mon `match` avec `Err(er) => return Err(er)`, en un caractère. La fonction doit donc renvoyer un `Result` : « `main` ne retournait rien, du coup `?` ne marchait pas ». Rien à renvoyer quand tout va bien : `Result<(), E>` et `Ok(())`.
```rust
let item_order = self.read_order(command)?;   // Err : on quitte order ici
```
**Différence avec Python** : une exception remonte sans rien d'écrit ; ici, chaque endroit d'où une erreur peut partir porte un `?`.
**Piège** : `?` quitte la fonction, mais n'annule rien. `self.pay(price)?;` puis `self.store(item)?;` : sac plein, et l'or est déjà dépensé. J'ai voulu inverser les deux lignes : sans assez d'or, l'objet devenait gratuit. Il faut tout vérifier d'abord, puis tout modifier. Et avec exactement le prix en poche, c'est `>=`, pas `>`.

## 24. Modules : `mod`, `pub` et `use` (28 déc.)
**En bref** : un module est une boîte avec un nom. Tout y est privé, sauf ce qui a `pub`. Avec mes mots, une ligne est refusée « car `staff` est privé » : dans `hotel::staff::salary()`, chaque porte du chemin doit être ouverte. Un code voit tout ce qui est dans son module et dans ceux qui l'entourent.
```rust
mod bank {
    pub struct Account { pub owner: String, balance: u32 }   // balance : réservé à bank
    impl Account { pub fn new(owner: &str) -> Account { /* … */ } }
}
let ada = bank::Account::new("Ada");   // Account { … } est refusé ici : un field est privé
```
**Différence avec Python** : `_balance` y est une politesse ; ici, le compilateur refuse (E0603 pour une fonction ou un module, E0616 pour un field).
**Piège** : j'ai cru que `shop::drinks::tea_price()` passait, parce que la fonction est `pub` : le module `drinks`, au milieu du chemin, ne l'était pas. Et un `use` est privé lui aussi : `pub use` pour le partager (trouvé seul dans `modules2`).
Des fields privés ne limitent pas **qui** modifie, mais **comment** : dans `arena`, `hero.characteristics_mut().take_damage(5)` passe, `.life = 500` est refusé (E0616). Il faut alors un `new` public pour créer la struct depuis un autre fichier (trouvé seul). (1er janv.)

## 25. Modules dans plusieurs fichiers (29 déc.)
**En bref** : `mod door;` ajoute le fichier `door.rs` au programme, une seule fois, dans `main.rs` : comme si son contenu était collé dans `mod door { … }`. `use` donne seulement un nom court à ce qui existe déjà ; sans lui, le chemin complet marche aussi.
```rust
// main.rs
mod player;
mod game;
// game.rs
use crate::player::Player;   // crate:: part de la racine, self:: du module où je suis
```
**Différence avec Python** : `import door` ouvre le fichier et donne le nom ; en Rust, ce sont deux gestes.
**Piège** : j'ai cru que `timer::Timer::new(30)` était refusé sans `use`, et que `use crate::timer::Timer;` suffisait sans `mod timer;`. C'est l'inverse : *could not find `timer` in the crate root*.

## 26. Génériques : `<T>` (29 déc.)
**En bref** : `T` veut dire type. C'est un type à remplir, comme un paramètre de fonction, mais pour un type. Avec mes mots, une fois que la valeur est créée avec un `i32`, « on est sûr que ce sera un int à chaque fois après ».
```rust
struct Dated<T> { day: u8, content: T }
impl<T> Dated<T> {                                   // impl<T> annonce T, Dated<T> s'en sert
    fn content(&self) -> &T { &self.content }        // lire, pour n'importe quel type
}
```
**Différence avec Python** : une liste y mélange tout sans rien vérifier ; ici, `1.0 + b.content()` est refusé à la compilation si `b` contient un texte. Pour mélanger dans un `Vec`, c'est un enum.
**Piège** : dans `main`, j'ai recopié le `Vec<T>` proposé par le compilateur : *cannot find type `T`*. Quand j'utilise un générique, j'écris un vrai type, `Vec<i32>`. Et dans l'`impl`, c'était l'inverse : `percent: u8` au lieu de `T`. Dans `history`, je rangeais l'état actuel à deux endroits (`name` et la liste) : `name` moved, E0382. Un seul endroit, et plus besoin de `clone`. (30 déc.)
`T` prend le type exact, sans convertir : `History::new("salut")` donne un `History<&str>`, pas un `String` (trouvé seul). (30 déc.)

## 27. Traits (30 déc. au 1er janv.)
**En bref** : avec mes mots, « un peu comme une classe abstraite qui oblige des structs à implémenter des trucs, et qui permet aussi des méthodes par défaut ». Plus exactement, une interface : un trait n'a aucun field, et un type peut en implémenter plusieurs, même `String` ou `Vec<String>`.
```rust
trait Enemy {
    fn name(&self) -> &str;                   // obligatoire : pas de corps
    fn is_boss(&self) -> bool { false }       // par défaut : remplaçable
}
impl Enemy for Zombie { fn name(&self) -> &str { "Zombie" } }
```
**Différence avec Python** : il suffit là-bas que la méthode existe au moment de l'appel ; ici, la promesse est écrite, et vérifiée même si personne n'appelle la méthode.
**Piège** : j'ai cru qu'un `impl` sans la méthode `title` marchait, parce que `main` ne l'appelait pas : E0046, *missing `title` in implementation*. Dans `fireworks`, j'ai fait signer le trait à `Show` seulement pour lui donner une méthode `seconds` : `garden.light(&balcony)` allumait un spectacle comme une fusée. J'ai essayé un texte inventé, un `panic!`, puis un `name` vide par défaut. La solution : `seconds` dans `impl Show`, sans le trait, et la ligne est refusée (E0277). Se demander : « est-ce que ce type **est** un feu ? », pas « a-t-il les méthodes ? ». (31 déc.) Dans `arena`, j'ai écrit `self` au lieu de `&self` dans tout le trait : `target.name()` prenait le monstre, qu'on m'avait seulement prêté (E0507). Et je cherchais des champs obligatoires : un trait n'impose que des méthodes. (1er janv.)

## 28. Lifetimes : `'a` (31 déc., 1er janv.)
**En bref** : la lifetime d'une valeur est la partie du code où elle est vivante, et un lien ne doit jamais servir après la mort de son propriétaire. Quand une fonction reçoit deux liens, « on ne sait pas si ça fait encore référence à `bob` » : l'étiquette `'a` dit d'où le résultat peut venir. Même étiquette : « ça peut être l'un ou l'autre ».
```rust
fn moderate<'a>(message: &'a str, banned: &str) -> &'a str   // vient de message, jamais de banned
struct Message<'a> { author: &'a str, text: &'a str }        // des liens : la struct ne possède aucun texte
```
`impl<'a> Chat<'a>` s'écrit comme `impl<T> Dated<T>` ; `trim()` et `split_once()` renvoient des liens vers le même texte, donc `chat_log` ne copie rien.
Un seul lien reçu (`fn clean(text: &str) -> &str`) : pas d'étiquette, le résultat vient forcément de lui. Avec deux, « Rust ne sait pas quel `&str` » sera renvoyé.
Le compilateur ne lit que la signature : une étiquette de trop, et du code correct est refusé (E0597).
**Différence avec Python** : un nom y garde l'objet en vie ; ici, un lien ne garde rien en vie, et `'a` ne prolonge rien.
**Piège** : j'ai cru que renvoyer `&stars` (un `String` créé dans la fonction) était refusé à cause du type. C'est parce que `stars` meurt au `}` (E0515). Propriétaire dehors : un lien suffit ; propriétaire dans la fonction : renvoyer le `String`. Dans `arena`, `fn name(self) -> &str` réclamait une étiquette, et j'ai mis des `'a` partout : le vrai problème était `self`, qui prend le héros. Avec `&self`, plus besoin. (1er janv.)
