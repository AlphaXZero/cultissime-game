# Feuille de route : de la fin du plan au début de Cultissime

Décidé le 22 décembre 2026 : **tout ce que Cultissime utilisera est vu ici d'abord**, en petits projets, avant la première ligne de code du projet. Ce fichier prend la suite de `plan.md`, qui couvre les 5 premières semaines.

## Les règles de la feuille de route

- **On ne repart jamais de zéro.** Chaque phase ajoute une couche à un projet qui existe déjà : le carnet de dépenses, puis le jeu 2D, puis le salon de discussion.
- **On ne revoit pas une notion validée.** Elle ressert dans le nouveau code, et c'est ça, la révision. Si elle a été oubliée, elle repasse dans « À revoir » du devlog, sans refaire tout le cours.
- **Chaque phase n'apprend que du nouveau**, listé dans « Nouveau ». « Sert déjà » rappelle ce qui doit être solide avant de commencer.
- **Pas de dates**, seulement une estimation en séances de 2 h. Comprendre passe avant les délais.
- Même méthode que `plan.md` : paris, Rustlings quand il y en a, scripts, vérification en 3 étapes, et « Acquis si » pour passer à la suite.
- Les crates citées ont été vérifiées le 22 décembre 2026. On revérifie leur version sur docs.rs au début de chaque phase.
- Ni le moteur du quiz, ni rien de Cultissime : un **salon de discussion** sert de projet d'entraînement pour toute la partie serveur. Il utilise les mêmes outils, mais sans la logique du jeu (questions, timer de manche, scores), que j'écrirai moi-même dans Cultissime.

## Vue d'ensemble

| Phase | Thème | Projet | Séances | Prépare l'étape de Cultissime |
|---|---|---|---|---|
| 0 | Bases de Rust (`plan.md`) | carnet de dépenses dans le terminal | 32 | 1 |
| 1 | Conception orientée objet | carnet de dépenses, remanié | 5 | toutes |
| 2 | Les crates de tous les jours | carnet de dépenses : JSON, dates, erreurs, accents | 3 | 2, 4, 5 |
| 3 | Interface graphique rapide (egui) | carnet de dépenses dans une fenêtre | 2 | 2 |
| 4 | Jeu 2D (ggez) | un jeu au choix | 6 | 2, 6 |
| 5 | Smart pointers et threads | petits scripts | 3 | 3 |
| 6 | `async` avec Tokio | petits scripts, puis un serveur de salon en local | 4 | 3 |
| 7 | Web : HTTP, Axum, WebSocket | salon de discussion | 4 | 4 |
| 8 | Base de données : SQL, PostgreSQL, SeaORM | salon de discussion : historique | 5 | 5 |
| 9 | Comptes et sécurité | salon de discussion : connexion | 3 | 7 |
| 10 | Interface Vue + TypeScript branchée sur Rust | salon de discussion : vrai client | 3 | 4, 6 |
| 11 | Qualité, CI et CD | salon de discussion : tests, CI, déploiement | 3 | 0 |

Environ 40 séances après le plan, à prendre comme un ordre de grandeur.

À la fin de la phase 11, j'écris la spécification de Cultissime (`docs/SPEC.md`) et j'apprends GitHub Issues et GitHub Project en même temps (voir la dernière section). Ensuite, je commence l'étape 2 de `docs/analysis.md`.

## Phase 1 : conception orientée objet (5 séances)

C'est mon point faible : elle peut durer plus longtemps, et ce n'est pas grave.

- **Sert déjà** : structs, enums, traits, génériques, modules (`plan.md`, semaines 2 à 4).
- **Nouveau** :
  - composition au lieu de l'héritage ;
  - champs privés, avec des méthodes `pub` à côté ;
  - le *newtype* (`struct Euros(u32)`) pour ne pas confondre deux nombres ;
  - un enum comme machine à états (menu, en cours, terminé) ;
  - les traits standards : `Display`, `Default`, `PartialEq`, `From`, `TryFrom`, `FromStr` (RL `23_conversions`) ;
  - générique ou `Box<dyn Trait>` ;
  - un enum d'erreur maison, avec `?` et `From`.
- **Pratique** : remanier le carnet de dépenses, sans ajouter de fonctionnalité. Puis deux ou trois petits exercices de conception, par exemple un distributeur de boissons en machine à états.
- **Acquis si** : je justifie chaque struct, trait et module du carnet, et je choisis seul entre enum, trait et générique.

## Phase 2 : les crates de tous les jours (3 séances)

- **Sert déjà** : traits standards et erreurs maison (phase 1), `derive` (semaine 2).
- **Nouveau** :
  - `serde` et `serde_json`, avec un enum étiqueté `#[serde(tag = "type")]` : c'est la forme des messages WebSocket de Cultissime ;
  - les macros, juste pour comprendre ce que fait un `derive` (RL `21_macros`) ;
  - `chrono` pour les dates ;
  - `thiserror` et `anyhow` pour les erreurs ;
  - `unicode-normalization` pour ignorer les accents ;
  - `tracing` pour les logs.
- **Pratique, sur le carnet** :
  - sauvegarder en JSON au lieu du format maison ;
  - dater chaque dépense ;
  - remplacer l'enum d'erreur écrit à la main par `thiserror` ;
  - une recherche où « cafe » trouve « Café ».
- **Acquis si** : je lis la documentation d'une crate inconnue sur docs.rs et je l'utilise seul.

## Phase 3 : interface graphique rapide avec egui (2 séances)

- **Crate** : `eframe` (qui contient `egui`), version 0.38. On implémente le trait `eframe::App` : sa méthode `ui(&mut self, ...)` redessine toute la fenêtre plusieurs fois par seconde (*immediate mode*).
- **Sert déjà** : traits (implémenter celui d'une crate), closures (semaine 5), `&mut self`.
- **Nouveau** : la boucle d'affichage, et l'état de l'application gardé dans une struct.
- **Pratique** : le carnet de dépenses dans une fenêtre. La logique reste dans `lib.rs` sans changer, et seule l'interface est nouvelle.
- **Acquis si** : passer du terminal à la fenêtre n'a modifié aucune ligne de la logique. Le moteur de Cultissime devra fonctionner pareil, sans savoir qui l'affiche.

## Phase 4 : jeu 2D avec ggez (6 séances)

Le jeu sert à vérifier que j'ai tout compris de la partie « langage ».

- **Crate** : `ggez` 0.10. Le jeu est une struct qui implémente le trait `EventHandler`, avec `update` pour la logique et `draw` pour l'affichage. Pas d'`async`, et Linux est pris en charge.
- **Pourquoi pas Tauri ni iced** :
  - Tauri fait des applications de bureau dont l'interface est une page web : ce n'est pas un moteur de jeu.
  - iced est une bibliothèque d'interface et non de jeu, et sa documentation prévient qu'elle suppose déjà maîtrisés les futures, les streams et les lifetimes.
  - Pour une fenêtre simple, egui (phase 3) suffit.
- **Sert déjà** : tout ce qui précède. Conception (phase 1), `Vec` d'ennemis, enum pour l'état du jeu, modules, tests.
- **Nouveau** :
  - la boucle de jeu, et `Duration` et `Instant` pour mesurer le temps ;
  - les collisions simples ;
  - charger une image et un son.
- **Pratique** : un jeu au choix, petit mais complet : Snake, Pong, un casse-briques ou un Asteroids, par exemple.
- **Acquis si** : la logique du jeu se teste avec `cargo test`, sans ouvrir de fenêtre, et je justifie mes structs et mes traits.

## Phase 5 : smart pointers et threads (3 séances)

- **Livre** : chapitres 15 et 16. **Rustlings** : `19_smart_pointers`, `20_threads`.
- **Sert déjà** : ownership et emprunts, `Box<dyn Trait>` (phase 1).
- **Nouveau** :
  - `Rc` et `RefCell`, pour les connaître ;
  - `Arc` et `Mutex` ;
  - `thread::spawn` et `move` dans une closure ;
  - les channels `std::sync::mpsc` ;
  - `Send` et `Sync`.
- **Pratique** :
  - un compteur de mots réparti sur plusieurs threads ;
  - **un thread qui possède un état et le modifie selon les messages qu'il reçoit par un channel** : c'est déjà le modèle d'une salle de Cultissime, sans `async`.
- **Acquis si** : j'explique pourquoi `Rc` ne passe pas d'un thread à l'autre, et j'écris seul le thread qui possède un état.

## Phase 6 : `async` avec Tokio (4 séances)

- **Livre** : chapitre 17, puis le tutoriel de Tokio (https://tokio.rs/tokio/tutorial). **Crate** : `tokio` 1.x.
- **Sert déjà** : threads, channels et `Arc` (phase 5). `async` reprend les mêmes idées, avec des tâches légères à la place des threads.
- **Nouveau** :
  - `async` et `.await`, et un futur qui ne fait rien tant qu'on ne l'attend pas ;
  - `#[tokio::main]` et `tokio::spawn` ;
  - les channels `mpsc`, `oneshot` et `broadcast` ;
  - `tokio::time` (`sleep`, `interval`, `timeout`) et `tokio::select!` ;
  - `#[tokio::test]` ;
  - les pièges : bloquer une tâche avec `std::thread::sleep`, ou garder un `Mutex` pendant un `.await`.
- **Pratique** :
  - réécrire en `async` le thread qui possède un état (phase 5) ;
  - un compte à rebours qui s'arrête quand le temps est écoulé **ou** quand tout le monde a répondu, avec `select!` ;
  - un serveur de salon en local, sans web, où plusieurs tâches parlent à une même tâche.
- **Acquis si** : j'écris seul une tâche qui possède un état, reçoit des messages et réagit à un timer.

## Phase 7 : web, avec HTTP, Axum et WebSocket (4 séances)

- **Crates** : `axum` 0.8 (fonctionnalité `ws`), `tower-http` (CORS), `futures` (découper un WebSocket en envoi et réception).
- **Sert déjà** : la tâche qui possède un état (phase 6), serde et l'enum étiqueté (phase 2), `tracing`.
- **Nouveau** :
  - HTTP : méthodes, codes de retour, JSON, tester avec `curl` ;
  - `Router`, *handlers*, extracteurs (`Path`, `Json`, `State`) ;
  - l'état partagé du serveur ;
  - transformer une erreur en réponse HTTP ;
  - le WebSocket : connexion, messages, déconnexion.
- **Pratique : le salon de discussion.**
  - une route HTTP qui liste les salons ;
  - un WebSocket par joueur ;
  - une tâche par salon, qui diffuse les messages à tout le monde ;
  - une page HTML minimale pour tester.
- **Acquis si** : deux navigateurs, dans le même salon, voient leurs messages, et j'explique qui possède l'état du salon.

## Phase 8 : base de données, avec SQL, PostgreSQL et SeaORM (5 séances)

- **Outils et crates** : PostgreSQL dans Docker Compose, `dotenvy` pour lire le `.env`, `sea-orm` 2.0 et `sea-orm-cli`.
- **Sert déjà** : `async` (phase 6), `chrono` (phase 2), conception (phase 1).
- **Nouveau** :
  - SQL directement dans `psql` : tables, clés primaires et étrangères, liens un-à-plusieurs et plusieurs-à-plusieurs, jointures ;
  - Docker Compose ;
  - des secrets dans `.env`, jamais commités ;
  - SeaORM : entités, migrations, requêtes, relations, transactions.
- **Pratique** : enregistrer les salons, les messages et les membres du salon de discussion, puis afficher l'historique à la connexion.
- **Acquis si** : je conçois seul trois tables liées, je les crée par migration et je les interroge avec SeaORM.

## Phase 9 : comptes et sécurité (3 séances)

- **Crates** : `argon2` pour hacher les mots de passe. Pour les sessions ou les jetons, on compare les crates au début de la phase.
- **Sert déjà** : Axum (phase 7), base de données (phase 8).
- **Nouveau** :
  - un mot de passe ne se stocke jamais, seulement son hachage ;
  - sessions ou jetons, et les cookies ;
  - ne jamais croire le navigateur : vérifier chaque message côté serveur ;
  - limiter les envois par seconde.
- **Pratique** : inscription et connexion dans le salon de discussion, en gardant un mode invité.
- **Acquis si** : j'explique ce qui se passe si la base est volée, et je choisis entre sessions et jetons pour Cultissime.

## Phase 10 : Vue et TypeScript branchés sur un serveur Rust (3 séances)

Je connais déjà un peu Vue. Cette phase porte seulement sur le lien avec Rust.

- **Outils** : Vite, Vue 3, TypeScript, ESLint, Prettier et `vue-tsc`.
- **Sert déjà** : le serveur WebSocket (phase 7) et l'enum étiqueté (phase 2).
- **Nouveau** :
  - des types TypeScript qui reflètent les enums Rust (unions discriminées) ;
  - l'API WebSocket du navigateur, dans un composable Vue ;
  - la reconnexion après une coupure.
- **Pratique** : le vrai client du salon de discussion, à la place de la page HTML minimale.
- **Acquis si** : un message ajouté côté Rust se reflète côté TypeScript sans que je cherche longtemps où.

## Phase 11 : qualité, CI et CD (3 séances)

Claude doit m'apprendre à écrire une CI et une CD moi-même, pas seulement les mettre en place.

- **Sert déjà** : tests (semaine 5), Clippy, `cargo fmt`, Docker Compose (phase 8).
- **Nouveau** :
  - tests d'intégration dans `tests/` ;
  - tester un *handler* Axum ;
  - une crate bibliothèque et une crate exécutable dans le même projet ;
  - **CI** (intégration continue) avec GitHub Actions : un *workflow*, ses *jobs* et ses *steps*, le cache de Cargo, et lire un échec. On y lance `cargo fmt --check`, `cargo clippy -- -D warnings` et `cargo test`, comme dans `CONTRIBUTING.md`, puis les vérifications du client Vue ;
  - **CD** (déploiement continu) : construire une image Docker du serveur, puis la déployer automatiquement quand `main` bouge. Les secrets de déploiement vont dans GitHub, jamais dans le code. L'hébergeur est à choisir à ce moment-là (voir `TODO.md`).
- **Pratique** : sur le salon de discussion, dans un dépôt d'essai séparé, jamais celui de Cultissime. Le code reste dans `learning/exercises/`, et seul ce dépôt d'essai va sur GitHub (à décider en début de phase).
- **Acquis si** : j'écris seul le *workflow* de CI, je comprends pourquoi un échec arrive, et une modification poussée sur le dépôt d'essai se retrouve déployée sans que j'intervienne.

## Ce que chaque étape de Cultissime réutilise

| Étape de `docs/analysis.md` | Déjà vu en phase |
|---|---|
| 2. Moteur du quiz dans le terminal | 1, 2 (JSON, accents), 3 (logique séparée de l'interface), 4 (tests sans interface) |
| 3. Une tâche Tokio par salle | 5, 6 |
| 4. Prototype temps réel | 7, 10 |
| 5. Base de données | 8 |
| 6. Partie complète | 4 (machine à états), 6 (timer), 7, 10 |
| 7. Comptes | 9 |
| 8. Packs et modération | 8, 9 |
| CI (étape 0) | 11 |
| CD | 11 |

## Avec la spécification : GitHub Issues et GitHub Project

Au moment d'écrire `docs/SPEC.md`, Claude m'apprend à organiser le travail sur GitHub, directement sur le vrai dépôt de Cultissime, puisqu'il n'y a pas encore de code à protéger.

- une *issue* par tâche, avec des *labels* et un *milestone* par jalon (M0, M1…) ;
- un GitHub Project en tableau (à faire, en cours, fait), relié aux *issues* ;
- une Pull Request qui ferme son *issue* avec `Closes #12` ;
- passer les tâches de `TODO.md` dans les *issues*.

**Acquis si** : je crée seul une *issue*, je la range dans le Project et je la ferme par une Pull Request.
