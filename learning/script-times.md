# Temps passé par script

Tenu par Claude à la fin de chaque séance, pour estimer la durée du script suivant.
Du `cargo new` à la dernière modification, pauses connues retirées. La relecture n'est pas comprise : compter environ 10 min de plus.
« Lignes » : tout le programme fini, `main` imposé compris. Absents : les programmes cassés à réparer (moins de 5 min) et ceux dont le temps est faussé par des reprises (`quests`, `cafe`, `escape`).

| Script | Date | Lignes | Minutes | Genre |
|---|---|---|---|---|
| quiz_calcul | 19 déc. | 37 | 37 | petit jeu |
| rectangle | 21 déc. | 41 | 22 | une struct |
| compte_bancaire | 21 déc. | 54 | 30 | une struct |
| pizza | 22 déc. | 79 | 78 | enum tout neuf |
| parking | 23 déc. | 80 | 31 | enum, déjà pratiqué |
| download | 23 déc. | 70 | 37 | enum, déjà pratiqué |
| grades | 23 déc. | 59 | 36 | `Vec` tout neuf |
| hangman | 24 déc. | 69 | 64 | jeu à concevoir |
| word_count | 25 déc. | 76 | 54 | `HashMap` tout neuf |
| quiz_score | 26 déc. | 64 | 32 | `Vec` et `HashMap` |
| contacts | 26 déc. | 97 | 110 | gros programme à concevoir |
| hero | 26 déc. | 82 | 33 | `Option` |
| settings | 29 déc. | 55 | 37 | générique tout neuf |
| history (étape 1) | 30 déc. | 42 | 38 | générique, conception d'une struct |
| guests | 31 déc. | 21 | 7 | deux fonctions sur un `Vec` |
| fireworks | 31 déc. | 109 | 61 | trait (étape 1 : 91 lignes en 28 min ; le reste : corriger la conception de `Show`, puis l'étape 2) |
| plant | 31 déc. | 58 | 20 | trait de mémoire (premier type : 8 min ; un 2e type et une méthode ajoutés ensuite, relectures comprises) |
| moderation | 31 déc. | 20 | 4 | une fonction avec `'a` |
| chat_log | 31 déc. | 83 | 39 | struct avec un lien, toute neuve (corrections après relecture : 10 min de plus) |
| best_player | 1er janv. | 49 | 9 | `Option<&T>` de mémoire, petit test |
| arena (étape 1) | 1er janv. | 100 | 59 | trait et plusieurs fichiers, à concevoir (bloqué un moment sur `self` au lieu de `&self` ; le rangement avec `Characteristics` : 45 min de plus, puis 25 min pour les fields privés) |

`escape` (28-29 déc., 207 lignes, plusieurs fichiers) : plus de 2 h, sur deux séances.
