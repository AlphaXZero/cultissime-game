# Rappels Rust

Une page au maximum, à relire en 2 minutes avant chaque séance.

## Commandes utiles

| Commande | Effet |
|---|---|
| `cargo new nom` | crée un projet dans le dossier `nom` |
| `cargo clippy` | donne des conseils sur le code |
| `cargo add rand` | ajoute la crate `rand` dans `Cargo.toml` |

## À ne pas oublier

- Un intervalle ou une comparaison : vérifier **les deux bouts**. Un dé, c'est `1..=6` ; « atteint 30 », c'est `>= 30`. Pour un tableau : `0..t.len()`, dernier indice `len() - 1`.
- Move : `let b = a;` ou `f(a)` **donne** la valeur, `a` devient invalide. Seul le **dernier propriétaire** la libère, à son `}`.
- Move ou copie ? Se demander **« possède-t-il quelque chose ailleurs ? »** Oui (`String`, `Vec`) : move. Non (nombres, `bool`, `char`, `&str`, tableau de nombres) : copie. **Sauf une struct** : jamais `Copy` toute seule, il faut `#[derive(Clone, Copy)]`.
- `.clone()` seulement si je **donne** la valeur **et** que j'ai encore besoin de l'original. Un clone qui fait taire E0382 cache souvent un bug.
- `&x` : lien **lecteur**. `&mut x` : lien **éditeur**, à 3 endroits : `let mut x`, le type `&mut String`, l'appel `&mut x`.
- À un moment donné : **plusieurs `&` ou un seul `&mut`**, jamais les deux, même dans un seul appel (`r.agrandir_comme(&r)` : E0502). Un prêt dure jusqu'à sa **dernière utilisation**.
- `mut c: Compte` : la fonction a **sa propre case** (un don), la modification reste chez elle. `c: &mut Compte` : une **flèche** vers la case de l'appelant, la modification arrive chez lui. Pareil dans une méthode : `mut self` prend, `&mut self` emprunte.
- Une slice `&s[0..3]` est un **lien** dont les bornes comptent des **octets** : une borne au milieu d'un `é` compile, mais **panique**. `s[i]` n'existe pas : `s.as_bytes()[i]`. `s.len()` compte aussi des octets ; des caractères : `s.chars().count()`.
- Une règle s'écrit **une seule fois**, dans le type qui **possède les données** dont elle a besoin : `Quest` avance, `QuestLog` la trouve.
- **`match`** quand chaque variant demande une décision : un variant ajouté demain ne compile plus (E0004). Un `==` (avec `#[derive(PartialEq)]`) ne pose qu'**une** question : le nouveau variant y passe en silence.
- À **gauche** de `=>`, on **sort** les valeurs (`Some(m)`, `OnRoad { delivery_man }`, `{ .. }` pour les ignorer). À **droite**, `Some(x)` **fabrique** un colis. Un `match` suivi de `;` jette sa valeur.
- « Aucun » s'écrit **`None`**, jamais `0`, `""` ni `Some(0)`. Une donnée qui n'existe que dans un état va **dans son variant**, pas dans un field `Option` à côté.
- **Lire sans prendre** : `match &x`, le `&` sur la valeur donnée, pas dans `Some(&p)`. Sinon, un `String` sorti est moved (E0382, ou E0507 derrière `&self`). Un nombre est copié, pas besoin de `&`. Comme `for x in &liste` : avec `&`, tout ce qui sort est un **lien**.
- **`if let`** : un seul cas compte. **`let Some(n) = x else { return; };`** : sinon, je **pars** (`return` quitte toute la fonction, `break` la boucle). Valeur de remplacement : `match`, ou `x.unwrap_or(0)` si `0` a le bon **sens**.
- **`while let Some(x) = liste.pop()`** : tant qu'il y en a. `pop()` donne le **dernier**, dans un `Option`.
- **`Result`** : `Ok(valeur)` ou `Err(raison)`. Si le programme doit réagir selon la raison, un **enum d'erreur**, avec la donnée du message dans le variant.
- **`?`** : sur `Ok`, donne la valeur ; sur `Err`, **quitte la fonction** avec l'erreur. La fonction doit renvoyer un `Result` avec le même type d'erreur.
- `?` **n'annule rien** : d'abord toutes les vérifications, ensuite toutes les modifications.
- `for x in liste` **prend** la liste (après, elle n'est pas vide : elle est moved, `liste.len()` est refusé), `&liste` la **lit**, `&mut liste` la **modifie** avec `*x += 1`. Si `li` est déjà un `&mut`, écrire `for x in li`.
- **Quel moment ?** « Faut-il connaître les valeurs pour voir le problème ? » Types, move, prêts : **refusé à la compilation**. Clé ou indice entre crochets (`liste[i]`, `map["Zoé"]`) : **panic au lancement**. S'il peut manquer : `.get()` ou `.get_mut()`, un `Option`.
- **`HashMap`** si je cherche par une **clé unique** et que l'**ordre ne compte pas** ; sinon **`Vec`**. Plusieurs infos sur **un** élément : une **struct**, qui se range dans les deux.
- Chercher sans donner : `fn find(&self, ...) -> Option<&Contact>`. `Option<Contact>` promet un **don**, donc une copie ou un trou.
- `HashMap` : `insert` **remplace** la valeur. Ajouter : `let n = map.entry(cle).or_insert(0); *n += 5;`. Entre parenthèses, le **point de départ**, pas la quantité.
- **Pas de trou** (E0507) : `liste[0]` sur des `String`, ou `self.name` depuis `&self`. Pour lire : `&liste[0]`, et `fn name(&self) -> &String { &self.name }`, un `&` dans le type **et** un dans le corps.
- Un nombre qui a un **sens** (`10` chiffres, `5` questions) : `const PHONE_LENGTH: usize = 10;`, pas la valeur en dur. Je l'oublie à chaque fois : relire mes nombres avant de dire « fini ».
- `x.saturating_sub(n)` **donne** le résultat, `x` ne change pas : `x = x.saturating_sub(n);`. Oublié deux fois.
- **Modules** : tout est privé sauf `pub`. Dans `a::b::c()`, **chaque** porte doit être ouverte, pas seulement la dernière. `pub struct` n'ouvre pas ses fields : chacun a son `pub`.
- **Fichiers** : `mod door;` dans `main.rs` **ajoute** `door.rs` ; `use` ne fait que **raccourcir** un nom. Sans `mod`, le fichier n'existe pas.
- **Génériques** : je **fabrique** avec `<T>` (`impl<T> Boite<T>`), j'**utilise** avec un vrai type (`Vec<i32>`). Si `T` m'embrouille, le remplacer par `String` et relire la ligne.
- **`item: &impl Playable`** : tout type qui a son `impl Playable for …`. Dans la fonction, seulement les méthodes du trait, jamais un field. Un type signe s'il **est** la chose (un feu, un bagage) ; pour une simple méthode, `impl Show` suffit.
- **Lifetimes** : un lien ne sert jamais après la mort de son propriétaire. `fn f<'a>(x: &'a str, y: &str) -> &'a str` : l'étiquette va seulement sur les liens d'où le résultat **peut venir**. Elle ne prolonge rien : un texte fabriqué dans la fonction se renvoie en `String` (E0515). Un lien dans une struct : `struct Message<'a> { text: &'a str }` ; par défaut, garder un `String`. *Missing lifetime specifier* sur une méthode : vérifier d'abord que c'est **`&self`**, pas `self`.
