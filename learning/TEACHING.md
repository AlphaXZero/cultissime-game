# Ce qui marche pour apprendre

Tenu par Claude à la fin de chaque séance : son propre bilan, plus mon retour. Relu au début de la séance suivante.
Une ligne par observation, avec la date. Une page au maximum : on retire ce qui est devenu une habitude.

## Ce qui marche

- Parier avant de lancer le code : mes erreurs de prévision deviennent les « Piège » du devlog. (16-17 déc.)
- Les bugs réalistes : la taxe appliquée deux fois, `1..5` qui s'arrête à 4. (17 déc.)
- Rustlings, et des séances d'environ 1 h. Plus long ne me gêne pas si la séance est bonne. (16-18 déc.)
- Après une mauvaise prévision, une autre explication et un nouvel exemple : le `if` sans `else` est passé au deuxième essai. (17 déc.)
- Un bug réaliste que je trouve moi-même en affichant la variable : `read_line` qui donne `"5\n8\n"`. (18 déc.)
- Un dessin de la mémoire pour répondre à ma question sur le coût de `trim()`. (18 déc.)
- Un échauffement avec les bugs que le script du jour peut contenir : je les ai évités ensuite en l'écrivant (`1..5`, le `\n`). (19 déc.)
- Une prévision sur une notion que j'ai trouvée seul (`const`). (19 déc.)
- Une preuve tirée de mon propre code (la ligne `let input = input.trim();` du quiz), l'image du surligneur, puis le programme cassé E0597 : le shadowing en mémoire est passé au 2e essai. (19 déc.)
- Le schéma Python et Rust côte à côte pour le move : « très bonne explication ». (19 déc.)
- Un script qui fait retomber dans un ancien piège (`let` dans une boucle) : réparé grâce à mon propre piège du 16 déc. dans le devlog. (19 déc.)
- Mon retour sur le jour 7 : « très bien, j'ai bien compris », malgré un endroit bruyant. (19 déc.)
- E0597 enfin compris en lisant les flèches du message, avec l'image du lien de partage et la table `to_uppercase()` / `trim()` reliée à mon piège de `crier`. (20 déc.)
- Une seule question pour classer les types (« possède-t-il quelque chose ailleurs ? »), appliquée à des types jamais vus (tableau, `Vec`) : prévision juste. (20 déc.)
- Le bug réaliste du `.clone()` qui fait taire E0382 et perd le badge : prévu juste, puis corrigé seul. (20 déc.)
- Une seule vérification en 3 étapes pour la notion du jour, « refaire » dans Rustlings (`move_semantics2`). (20 déc.)
- Mon retour sur le jour 8 : « très bonne séance, j'ai appris beaucoup de trucs », même si c'est encore difficile à utiliser. (20 déc.)
- L'image du lien de partage, lecteur ou éditeur, reprise de E0597 : `&` et `&mut` validés dans la même séance. (20 déc. après-midi)
- Après chaque mauvaise prévision, un nouvel exemple : trois fois, la suivante était juste. (20 déc. après-midi)
- Un « avant / après » où j'ai prévu exactement le résultat de Python : la différence est devenue claire. (20 déc. après-midi)
- Des `String` dès le départ, une règle en une question après quelques pas, la syntaxe montrée avant Rustlings : deux scripts et deux exercices réussis seul. (20 déc. après-midi)
- Mon retour sur le jour 9 : « bonne séance, j'y vois plus clair » ; j'aurais encore du mal à tout retrouver seul, ça viendra en répétant. (20 déc. après-midi)
- Les vrais messages de panic et d'erreur montrés après chaque pari (`Café`, E0502) : après un mauvais pari, le suivant (`Léa` / `Zoé`, `Ada_92`) était juste. (21 déc.)
- Le dessin des positions d'octets pour `as_bytes()` : « j'ai compris » tout de suite, après un blocage. (21 déc.)
- Mon idée « `push_str` déplace peut-être en mémoire » reprise pour expliquer pourquoi la règle des prêts existe. (21 déc.)
- Mon retour sur le jour 10 : « très très bonne séance, j'ai tout compris », juste la fin bizarre (le contre-exemple). (21 déc.)
- Le `@dataclass(frozen=True)` de Python pour dire qu'une instance est gelée par défaut : le pari suivant (`lea`) était juste. (21 déc. après-midi)
- Claude essaie des cas limites sur mes scripts (nom vide, `.profile`, `.config.json`) : deux vrais bugs trouvés, et une règle que j'ai choisie moi-même. (21 déc. après-midi)
- Le script « extension d'un fichier » en début de séance : slices et `as_bytes()` retrouvés sans aide. (21 déc. après-midi)
- Des consignes qui décrivent un comportement (« après le paiement, plus rien ») sans dire quel `self` mettre : trois choix justes, et le rectangle écrit de mémoire, « très gratifiant ». (21 déc. après-midi)
- La syntaxe nouvelle dans un tableau avant Rustlings, et je redemande quand je ne m'en souviens plus : « c'était très bien ». (21 déc. après-midi)
- Mon retour sur le jour 11 : « très bonne séance, j'ai beaucoup aimé ». (21 déc. après-midi)

## Ce qui ne marche pas

- Les exemples artificiels, avec une erreur qu'il faut faire exprès. (16 déc.)
- Me renvoyer au livre au lieu d'expliquer. (17 déc.)
- Comparer avec Java en dehors des types et des interfaces (`i++`). (17 déc.)
- Trop de questions dans un message : certaines restent sans réponse. Cinq au maximum, souvent moins (3 le 17 déc., 5 depuis le 18 déc.).
- Me faire expliquer une faute d'inattention, ou reposer une question d'« À revoir » à laquelle j'ai déjà répondu : ça m'agace. (18 déc.)
- Trop de questions sur le code à la suite : une vérification en 3 étapes pour chaque petit morceau (`trim`, `parse`, crate). (18 déc.)
- Une longue explication quand ma réponse est presque juste : corriger seulement mes petites erreurs d'expression. (19 déc.)
- Une révision qui se limite au script : la séance a été trop courte. (19 déc.)
- Un dessin de cases seul, sans lien avec une chose que je connais : j'ai répondu « une seule case ». (19 déc.)
- Une question ambiguë de Claude : « combien de textes existent » (au total ou en même temps ?). (19 déc.)
- Encore une question pas claire : « pourquoi `(a, v)` compile encore ? » après `Vec::from(a)`. Elle est passée en la comparant avec `pseudo`. (20 déc.)
- Move, `Copy` et les liens enchaînés vite : « ça devient compliqué ». (20 déc.)
- Un « indice pour chercher » donné sans que je le demande, sur l'erreur E0308 du script. (20 déc.)
- Interdire `&` dans le script alors que `trim()` donne déjà un `&str` : le script ne m'a pas fait pratiquer le move. (20 déc.)
- Il me manquait plein de choses pour bien faire les exercices (tableaux, `Vec`, `format!`) : je les découvrais en plein exercice. (20 déc.)
- « La case existe encore » après un move : j'en ai déduit que le code compilait. Dire d'abord « ça ne compile pas ». (20 déc. après-midi)
- Des mots inexacts de Claude : « caractères » pour `.len()`, qui compte des octets ; un avertissement Clippy annoncé qui n'est pas venu. (20 déc. après-midi)
- Trois relances sur « pourquoi pas de panic » alors que l'idée était là ; le contre-exemple `coupe_a_cinq` m'a paru artificiel (« tu le coupes exprès »). Une réponse juste sur le fond : la compléter moi-même. (21 déc.)
- Le 2e script prévu n'a pas eu le temps d'arriver. (21 déc.)
- Claude avait arrêté de me faire lancer le code moi-même : j'aimais bien de temps en temps. (20 déc. après-midi)
- Une consigne qui laisse éviter la notion : `peut_contenir` avec deux nombres au lieu d'un `&Rectangle`. (21 déc. après-midi)

## À essayer

- Une question de vérification compare avec un cas déjà vu (« comme `pseudo` tout à l'heure »). (20 déc.)
- Une pause à mi-séance, proposée par Claude. (20 déc. après-midi)
- Me faire lancer moi-même, de temps en temps, le code d'un pari. (20 déc. après-midi)
- Au début des prochaines séances, un petit script qui mélange move, `&` et `&mut`, pour apprendre à tout retrouver seul. (20 déc. après-midi)
- Pour imposer une notion dans un script, écrire l'appel dans la consigne (`grand.peut_contenir(&petit)` doit compiler) au lieu d'une règle à interpréter. (21 déc. après-midi)
- Au début de la prochaine séance, retaper une struct et son `impl` de zéro, à froid, pour retenir la forme. (21 déc. après-midi)
- Une faute de frappe : montrer le message du compilateur et passer à la suite. (18 déc.)
- Regrouper les petites corrections en une seule demande : demandées une par une, je ne relance plus le code entre deux. Claude relance toujours lui-même. (18 déc.)
- Donner un programme cassé à réparer, plutôt qu'une prévision, quand une notion bloque.
- Corriger un mot de vocabulaire en donnant tout de suite la raison, sauf ceux que je garde exprès (« redéclarer », voir mon profil). (19 déc.)
- Dire « au total » ou « en même temps » dans les questions sur la mémoire. (19 déc.)
