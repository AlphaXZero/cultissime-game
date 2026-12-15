# Cultissime : mini analyse

*14 décembre 2026. Version courte, à compléter. « À confirmer » signale un choix qui n'est pas encore décidé.*

## 1. L'idée

Un quiz multijoueur en temps réel sur le web, dans l'esprit de PopSauce : on rejoint un salon, tout le monde voit la même question, et on répond le plus vite possible. On peut jouer sans compte.

## 2. Choix techniques

| Partie | Choix | Raison |
|---|---|---|
| Backend | **Rust + Axum** | WebSocket intégré, bien adapté au temps réel |
| Temps réel | **Tokio** | une tâche par salon, qui gère les joueurs, le chrono et les scores |
| Base de données | **PostgreSQL** (via Docker) | données reliées entre elles |
| Accès à la base | **SeaORM** | un ORM, car il y a beaucoup de liaisons entre les tables ; le SQL direct reste possible pour les requêtes complexes |
| Front-end | **React + TypeScript** | très utilisé et recherché, déjà pratiqué |

Pas de Redis : avec un seul serveur, l'état des parties tient en mémoire.

## 3. Périmètre

**Version 1**
- créer un salon public ou privé (avec code) et le rejoindre
- jouer une partie complète, en invité ou avec un compte
- deux cotations : au temps, ou validation par l'hôte en fin de partie
- gérer son salon : exclure un joueur, fermer
- créer un compte, se connecter, voir son historique et ses statistiques
- proposer un pack de questions, validé ou refusé par un administrateur

**Bonus, seulement si la version 1 est finie**
- votes sur les questions, modes élimination et équipes, abonnement simulé, cosmétiques, aide par IA

## 4. Données principales

| Table | Contenu |
|---|---|
| `membre` | pseudo, email, mot de passe haché, rôle (membre ou admin) |
| `pack` | titre, auteur, officiel ou non, statut (en attente, validé, refusé) |
| `question` | pack, énoncé, image ou son éventuel |
| `reponse_acceptee` | question, texte (« France », « la France »…) |
| `partie` | pack, cotation, date de début et de fin |
| `participation` | partie, pseudo, membre (vide pour un invité), score, rang |
| `reponse_joueur` | participation, question, texte saisi, temps de réponse, correcte ou non (une ligne par essai) |

- `reponse_joueur` manquait dans l'ancienne analyse. Elle est indispensable pour la validation par l'hôte et pour les statistiques.
- Le **salon** n'est pas en base : il vit en mémoire et disparaît à la fermeture. La `partie` reste, donc l'historique aussi.

## 5. Déroulement d'une partie

1. L'hôte lance la partie.
2. Le serveur envoie la question à tous et démarre le chrono.
3. Les joueurs, hôte compris, envoient leurs réponses. **Plusieurs essais sont permis** tant que le temps n'est pas écoulé. **Le serveur note l'heure de réception** ; celle du navigateur n'est jamais utilisée.
4. La question se termine quand le temps est écoulé. En cotation au temps, elle se termine aussi dès que tout le monde a trouvé. Une réponse en retard est refusée.
5. Selon la cotation :
   - **au temps** : le serveur compare avec les réponses acceptées (sans tenir compte des majuscules ni des accents), puis affiche le classement ;
   - **validation par l'hôte** : le dernier essai de chaque joueur est gardé, et l'hôte l'accepte ou le refuse à la fin. Comme l'hôte joue aussi, les pseudos sont masqués pendant la validation (à confirmer).
6. On recommence jusqu'à la dernière question ou au score à atteindre, puis le classement final est enregistré.

**Messages WebSocket de base**
- Client vers serveur : `rejoindre`, `lancer`, `repondre`, `valider_reponse`, `exclure`
- Serveur vers client : `etat_salon`, `question`, `fin_question`, `classement`, `a_valider`, `fin_partie`

## 6. Étapes

Pas de dates : on passe à l'étape suivante quand la précédente est comprise et fonctionne.

1. **Bases de Rust** : ownership, `struct`, `enum`, `match`, `Result`, traits, collections
2. **Moteur de quiz dans le terminal** : questions, essais, score, avec des tests ; ni web ni base
3. **Async avec Tokio** : tâches, channels, chrono
4. **Prototype temps réel** : Axum et WebSocket, deux navigateurs, un salon, une question
5. **Base de données** : SeaORM, packs et questions
6. **Partie complète** : salons, gestion par l'hôte, les deux cotations, interface React
7. **Comptes**, historique et statistiques
8. **Packs proposés** et modération

Le moteur de l'étape 2 est réutilisé ensuite : ce n'est pas un exercice jetable.

## 7. Risques

- **Async et temps réel** sont les parties les plus difficiles en Rust. Ne pas les aborder avant d'être à l'aise avec les bases.
- **Équité** : un joueur avec une connexion lente est désavantagé. Limite acceptée pour la version 1, à mesurer sur le prototype.
- **Déconnexions** : un joueur doit pouvoir revenir dans la partie. Si l'hôte part, un autre joueur prend le rôle.

## 8. À décider plus tard

- Combien de points pour les joueurs qui répondent juste, mais pas en premier ?
