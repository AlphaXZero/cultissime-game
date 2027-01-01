# Apprendre les bases de Rust

**Du mardi 15 décembre 2026 au dimanche 17 janvier 2027 : 5 semaines, 32 séances de 2 h, soit 64 h.**
Repos le 25 décembre et le 1er janvier. Aucun lien avec Cultissime : des petits scripts, puis un projet test.

| Semaine | Thème | À la fin, tu sais… |
|---|---|---|
| 1 | Outils et syntaxe | écrire un petit programme et le lancer avec Cargo |
| 2 | Ownership et structs | dire qui possède une valeur, et quand la prêter |
| 3 | Enums et collections | représenter des choix, gérer des listes et des textes |
| 4 | Erreurs, modules, traits | gérer les erreurs proprement et organiser ton code |
| 5 | Tests et projet test | construire seul un petit programme complet |

## L'objectif

**Pour le dimanche 28 février 2027 : mon propre jeu 2D, jouable**, dont je sais expliquer chaque struct et chaque trait. Il correspond aux phases 1 à 4 de la [feuille de route](roadmap.md).

| Étape | Date visée | Fait |
|---|---|---|
| Un petit script de traits en partant de zéro, sans aide | 3 janv. | 31 déc. (`plant`, en 8 min, sans rien regarder) |
| Le gros programme de révision, qui ne plante sur aucune saisie | 10 janv. | |
| Le carnet de dépenses, écrit seul et expliqué sans notes | 17 janv. | |
| Le carnet dans une fenêtre (egui) | début févr. | |
| Le jeu 2D | 28 févr. | |

Point sur l'objectif à chaque révision. Comprendre passe avant les dates.

## Les petits tests

À chaque révision, à la place de l'échauffement : 15 min, sans la fiche ni le devlog. Quatre codes à prévoir (refusé, panic, ou ce qui s'affiche), dont au moins un ancien piège de « À revoir », puis une petite fonction à écrire de zéro. Le score sert à voir ce qui progresse : ce qui est raté va dans « À revoir ».

| Date | Prévoir (sur 4) | Écrire de zéro | Solide | À revoir |
|---|---|---|---|---|
| 1er janv. | 1 | réussi en 9 min (`best_player`), sans aide | voir un résultat faux, `Option<&T>`, rien de copié | `match x` qui move un `String`, une slice qui coupe un `É`, quand `'a` est obligatoire |

## Une séance (environ 2 h, sans les pauses)

2 h par jour est un minimum visé, pas un plafond : je peux faire plus d'une séance dans la journée.

| Durée | Quoi |
|---|---|
| 10 min | Réexpliquer la notion de la veille, sans regarder |
| 35 min | Explications de Claude, expériences et prévisions (le livre en référence) |
| 60 min | Exercices Rustlings, puis script du jour |
| 15 min | Relecture avec Claude, puis noter ce qui reste flou |

**Temps d'étude : 47 h 12** au 1er janvier, pauses exclues (les jours 1 et 5 n'ont pas été mesurés). Palier de 10 h passé le 21 décembre, palier de 20 h le 23, palier de 30 h le 26, palier de 40 h le 30 ; prochain palier : 50 h.

Si un jour n'est pas acquis, refais-le le lendemain et décale la suite. Comprendre passe avant les dates.

Une séance peut se faire en plusieurs fois, sur un ou plusieurs jours : on s'arrête après une notion validée, jamais au milieu. Dans la grille, « Prévu » ne bouge pas ; « Fait le » donne la date réelle et la durée, et « en cours » indique où on s'est arrêté.

## Les outils

| Outil | À quoi il sert |
|---|---|
| `rustup` | installe Rust et le met à jour |
| `rustc` | le compilateur : transforme un fichier `.rs` en programme |
| `cargo` | l'outil de tous les jours : crée, compile, lance, teste, ajoute des bibliothèques |
| `rustfmt` | met le code en forme |
| `clippy` | signale les maladresses et propose mieux |
| rust-analyzer | extension VS Code : erreurs en direct, types, autocomplétion |
| Rustlings | petits exercices à corriger, dans le terminal |

**Commandes à connaître**

| Commande | Effet |
|---|---|
| `cargo new mon_script` | crée un projet |
| `cargo check` | vérifie le code sans créer le programme (rapide) |
| `cargo run` | compile et lance |
| `cargo test` | lance les tests |
| `cargo fmt` | met en forme |
| `cargo clippy` | donne des conseils |
| `rustc --explain E0382` | explique un code d'erreur |

## Installation (séance du 15 décembre)

Rust est déjà installé sur ce PC, mais en 1.93 : il faut le mettre à jour. `gcc`, nécessaire à Rust, est présent.

1. Mettre Rust à jour :

```bash
rustup update
```

2. Vérifier la version :

```bash
rustc --version
```

3. Installer l'extension VS Code :

```bash
code --install-extension rust-lang.rust-analyzer
```

4. Installer Rustlings :

```bash
cargo install rustlings
```

5. Créer les exercices dans ce dossier :

```bash
cd ~/Bureau/Cultissime/learning && rustlings init
```

Ensuite, lance `rustlings` depuis le dossier `rustlings/` créé.

*Sur un PC sans Rust, on commence par installer `rustup` en suivant https://rustup.rs.*

## La grille

« Livre » désigne le Rust Book, « RL » les dossiers d'exercices Rustlings.

### Semaine 1 : outils et syntaxe

| Fait | Prévu | Fait le | Objectif | Livre | Pratique | Acquis si tu sais… |
|---|---|---|---|---|---|---|
| [x] | Mar 15 déc. | 15 déc., en 2 fois | Installation, premier programme | 1.1 à 1.3 | Hello World avec `rustc`, puis avec `cargo` | expliquer la différence entre `rustc` et `cargo` |
| [x] | Mer 16 | 16 déc. (1 h 10) | Variables, `mut`, types | 3.1, 3.2 | RL `00`, `01` ; script : calcul de ton âge en jours | dire pourquoi une variable ne change pas par défaut |
| [x] | Jeu 17 | 16 déc. (40 min) | Fonctions | 3.3, 3.4 | RL `02` ; script : convertisseur °C / °F | écrire une fonction qui renvoie une valeur sans `return` |
| [x] | Ven 18 | 17 déc. (1 h 05) | Conditions et boucles | 3.5 | RL `03` ; script : FizzBuzz | choisir entre `loop`, `while` et `for` |
| [x] | Sam 19 | 18 déc., en plusieurs fois (durée non mesurée) | Lire le clavier, ajouter une bibliothèque | 2 | « Devine le nombre », en suivant le livre | lire une saisie et la convertir en nombre |
| [x] | Dim 20 | 19 déc. (55 min, en faisant autre chose à côté) | **Révision** | | Script : quiz de calcul mental (5 additions au hasard, score, « Rejouer ? ») | le faire marcher sans copier |

### Semaine 2 : ownership et structs

La semaine la plus importante. Il est normal de se battre avec le compilateur.

| Fait | Prévu | Fait le | Objectif | Livre | Pratique | Acquis si tu sais… |
|---|---|---|---|---|---|---|
| [x] | Lun 21 déc. | 19 déc. (1 h 05) | Ownership : qui possède quoi | 4.1 | Dessiner à la main trois exemples du livre | expliquer ce qu'est un *move* |
| [x] | Mar 22 | 20 déc. (1 h 55) ; aussi RL `04` 1 à 3 | Move, `clone`, `Copy` | 4.1, survol de 8.1 | RL `05`, début de `06` | prévoir si une variable est encore utilisable |
| [x] | Mer 23 | 20 déc. (1 h 30, de 15 h 08 à 16 h 38) ; RL `06` fini | Emprunts `&` et `&mut` | 4.2 | Fin de RL `06` ; 2 ou 3 petits scripts où le move arrive vraiment, puis les réécrire avec `&` | donner les deux règles des références |
| [x] | Jeu 24 | 21 déc. (1 h 10, de 8 h 28 à 10 h 25, sans les 47 min de pause) ; fin de RL `04` ; 2e script (extension d'un fichier) fait au début du jour 11 | Slices, `&str` et `String` | 4.3 | RL `04` ; script : premier mot d'une phrase | choisir `&str` ou `String` en paramètre |
| | Ven 25 | | *Repos* | | | |
| [x] | Sam 26 | 21 déc. (2 h 20, de 13 h 22 à 19 h 00, sans les 3 h 18 de pause) ; avant : script extension d'un fichier ; après : scripts commande et rectangle | Structs et méthodes | 5.1 à 5.3 | RL `07` ; script : rectangle (aire, comparaison) | choisir entre `self`, `&self` et `&mut self` |
| [x] | Dim 27 | 21-22 déc. (1 h 20, de 23 h 03 à 0 h 25) ; aussi scripts thermostat (struct à froid), lettre et paris bancaires | **Révision** | | Script : compte bancaire (dépôt, retrait, solde) | expliquer chaque `&` de ton code |

### Semaine 3 : enums et collections

| Fait | Prévu | Fait le | Objectif | Livre | Pratique | Acquis si tu sais… |
|---|---|---|---|---|---|---|
| [x] | Lun 28 déc. | 22 déc. (3 h 21, de 9 h 03 à 10 h 19 puis de 18 h 36 à 20 h 41, sans la pause) ; RL `08` fini ; scripts compte_etat et pizza ; premier `match` avancé du jour 14 ; variants avec données à revoir | Enums et `Option` | 6.1 | Début de RL `08` | dire pourquoi Rust n'a pas de `null` |
| [x] | Mar 29 | 23 déc. (environ 2 h 15, de 11 h 38 à 14 h 08, sans une pause d'environ 15 min) ; scripts promo, parking et download ; calculatrice faite au début du jour 15 | `match`, `if let`, `let...else` | 6.2, 6.3 | D'abord 2 ou 3 petits scripts sur les variants avec données (RL `08` est déjà fini) ; script : calculatrice | traiter tous les cas d'un enum |
| [x] | Mer 30 | 23 déc., 2e séance du jour (2 h 28, de 20 h 06 à 23 h 10, sans les 36 min de pause) ; scripts calculator, grades et quests | Listes avec `Vec` | 8.1 | Script : moyenne, minimum et maximum de notes | parcourir et modifier une liste |
| [x] | Jeu 31 | 24 déc. (environ 2 h 12, de 18 h 59 à 22 h 36, sans une pause de 1 h 25) ; RL `09` fini ; scripts print_score, text_test et hangman ; `quests` rangé (`label`, `Quest::advance`). Reste dans hangman : sortir tôt quand la partie est finie, renommer `has_changed` | Textes | 8.2 | RL `09` | dire pourquoi `texte[0]` ne marche pas |
| | Ven 1 janv. | | *Repos* | | | |
| [x] | Sam 2 | 25 déc. (2 h 26, de 13 h 38 à 16 h 25, sans les 21 min de pause) ; RL `11` fini ; scripts stock, transfer et word_count ; `quests` repassé en `u8` avec `saturating_add`. Pas fait : le petit script qui mélange d'anciennes notions | `HashMap` | 8.3 | RL `11` ; script : compteur de mots | associer une clé à une valeur et la mettre à jour |
| [x] | Dim 3 | 26 déc. (environ 3 h 03, de 0 h 17 à 3 h 27, sans les 7 min de pause) ; scripts waiting_list, quiz_score et contacts. Reste dans contacts : un numéro comme `abcdefghij` est accepté (pour la révision du 10 janv.) | **Révision** | | Script : répertoire de contacts (ajouter, chercher, supprimer) | choisir entre `Vec` et `HashMap` |

### Semaine 4 : erreurs, modules, traits

| Fait | Prévu | Fait le | Objectif | Livre | Pratique | Acquis si tu sais… |
|---|---|---|---|---|---|---|
| [x] | Lun 4 janv. | 26 déc., 2e séance du jour (2 h 05, de 13 h 01 à 20 h 44, sans les 5 h 38 de pause) ; RL `12` fini ; script hero fait seul (`while let` oublié, puis retrouvé avec un rappel). Reste dans hero : un nom pour le `1` écrit deux fois, « à mains nues », `damage_dealt` | `Option` en pratique | relire 6.1 et 6.3 | RL `12` | éviter `unwrap()` |
| [x] | Mar 5 | 27 déc. (2 h 30, durée donnée par moi : séance coupée entre 10 h 00 et 16 h 02) ; RL `13` : `errors1` à `errors4` ; script cafe. cafe est laissé tel quel, à ma demande : je préfère repartir sur du neuf. Pas fait : la suite de contacts, prévue le 10 janv. | `Result` et `?` | 9.1 à 9.3 | RL `13` (saute ce qui parle de traits) | renvoyer une erreur au lieu de planter |
| [x] | Mer 6 | 28 déc. (2 h 10, de 17 h 17 à 19 h 58, sans les 31 min de pause, puis 1 h 30, de 23 h 04 à 0 h 33) ; RL `10` fini ; script clinic. Fichiers (`mod` et `use`) validés au début du jour 22. escape marche et la triche depuis `main` est refusée (vérifié par Claude) ; il est laissé tel quel, à ma demande : `play` pas découpé en `open` et `take`, objet pris mais pas retiré de la maison. La prochaine fois, du neuf. `book_loans` abandonné, à ma demande | Modules et fichiers | 7.1 à 7.5 | RL `10` ; un petit programme neuf à ranger dans plusieurs fichiers (à la place des contacts, à ma demande) | utiliser `mod`, `use` et `pub` |
| [x] | Jeu 7 | 29 déc. (1 h 45, de 15 h 14 à 20 h 27, sans les pauses) ; fin des modules (`mod` et `use` dans plusieurs fichiers) ; RL `14` fini ; scripts dated et settings. Pas fait : le script history, prêt dans `exercises/history_instructions.md`, pour commencer la prochaine séance | Génériques | 10.1 | RL `14` ; script : réglages d'un jeu | lire `Vec<T>` et `Option<T>` |
| [x] | Ven 8 | 30 déc. (2 h 00, de 11 h 57 à 12 h 47 puis de 19 h 31 à 20 h 58, sans la pause), puis 31 déc. (environ 1 h 40, de 9 h 38 à 11 h 37, sans une pause d'environ 19 min) ; RL `15` et `errors5` finis ; étape 1 du script history (l'étape 2, `redo`, reste possible) ; scripts playlist et show_minute (programmes à réparer), guests et fireworks (à la place des formes, étapes 1 et 2 réussies). `errors6` et le mini-trait de mémoire faits ensuite. Reste dans fireworks : `PER_SECOND` sans `S` et trois fichiers vides à supprimer | Traits | 10.2 | RL `15`, puis `errors5` et `errors6` du RL `13` ; script : formes avec un trait `Aire` | définir un trait et l'implémenter |
| [x] | Sam 9 | 31 déc., 2e séance du jour, en 2 fois (1 h 48 : de 14 h 43 à 16 h 21, sans les 41 min de pause, puis de 17 h 40 à 18 h 31) ; RL `16` fini ; scripts plant (mini-trait de mémoire), moderation et chat_log (fait seul, puis espaces autour de l'auteur et du texte corrigées) | Lifetimes, l'idée générale | 10.3 | RL `16` | dire quel problème elles évitent |
| [ ] | Dim 10 | en cours : 1er janv. (2 h 19, de 21 h 10 à 23 h 33, sans les 4 min de pause, puis environ 30 min, jusqu'à 0 h 05). Petit test fait (1 sur 4, puis `best_player` réussie) ; programme `arena` (`exercises/arena_instructions.md`) : étape 1 réussie, puis rangée avec la struct `Characteristics`, aux fields privés. Reste : étape 2 (commandes et erreurs), étape 3 (jeu au clavier), RL `quiz2` et `quiz3`, revue de la semaine | **Révision** | | Premier petit test ; RL `quiz2` et `quiz3` ; un gros programme neuf, par étapes, qui mélange erreurs, modules, génériques et traits (ou la suite de contacts, si je préfère) | saisir n'importe quoi sans planter le programme |

### Semaine 5 : tests et projet test

**Projet test : un carnet de dépenses dans le terminal.** Ajouter une dépense (montant, catégorie, description), les lister, en supprimer, voir le total par catégorie, et tout retrouver au prochain lancement.

| Fait | Prévu | Fait le | Objectif | Livre | Pratique | Acquis si tu sais… |
|---|---|---|---|---|---|---|
| [ ] | Lun 11 janv. | | Tests | 11.1, 11.3 | RL `17` ; tester le compte bancaire | écrire un test qui réussit et un qui vérifie une erreur |
| [ ] | Mar 12 | | Closures et itérateurs | 13.1, 13.2 | RL `18` | utiliser `map`, `filter` et `collect` |
| [ ] | Mer 13 | | Projet : données | | Structs et enums ; ajouter et lister | justifier tes structs |
| [ ] | Jeu 14 | | Projet : menu et erreurs | | Menu, suppression, saisies invalides | gérer les erreurs sans planter |
| [ ] | Ven 15 | | Projet : fichier et totaux | 12.2 | Sauvegarde, chargement, total par catégorie | lire et écrire un fichier |
| [ ] | Sam 16 | | Projet : qualité | | Tests, `cargo fmt`, `cargo clippy` ; la logique dans `lib.rs`, le menu dans `main.rs` (l'interface egui de la feuille de route la réutilisera) | n'avoir aucun avertissement |
| [ ] | Dim 17 | | **Bilan** | | Présenter ton code à Claude, qui te questionne | répondre sans regarder tes notes |

## Bases acquises si…

- [ ] j'explique ownership, move et emprunt avec mes mots
- [ ] je comprends la plupart des erreurs du compilateur sans aide
- [ ] j'utilise `match`, `Option` et `Result` naturellement
- [ ] je range un programme dans plusieurs fichiers, avec des tests
- [ ] le carnet de dépenses marche et je l'ai écrit moi-même

Si deux cases ou plus restent vides, une semaine de plus vaut mieux que de passer à la suite.

**Pas dans ce plan :** smart pointers, threads et async (chapitres 15 à 17).

**Après ce plan :** la [feuille de route](roadmap.md). Elle couvre, avant tout code de Cultissime, tout ce que le projet utilisera : conception orientée objet, crates courantes, egui, un jeu 2D, threads, async, Axum, SeaORM, comptes, Vue et CI.

## Ressources

- Rust Book (anglais, à jour) : https://doc.rust-lang.org/book/
- Version avec quiz intégrés (anglais) : https://rust-book.cs.brown.edu/
- Traduction française : https://jimskapt.github.io/rust-book-fr/ (faite par la communauté, la numérotation et le contenu peuvent différer ; en cas de doute, la version anglaise fait foi)
- Rustlings : https://rustlings.rust-lang.org/
- Exemples courts par thème : https://doc.rust-lang.org/rust-by-example/
