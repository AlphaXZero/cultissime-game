# Ce qui marche pour apprendre

Tenu par Claude à la fin de chaque séance : son propre bilan, plus mon retour. Relu au début de la séance suivante.
Une ligne par observation, avec la date. Une page au maximum : on retire ce qui est devenu une habitude.
Première revue de la semaine le 26 déc. : les observations des jours 1 à 18 sont regroupées par méthode, et les préférences durables sont passées dans mon profil (`CLAUDE.md`).

## Ce qui marche

**Expliquer**

- Python et Rust côte à côte : le move (« très bonne explication », 19 déc.), `frozen=True` pour une instance gelée (21 déc.), `iter` et `next` pour `.chars()` (24 déc.).
- Un dessin relié à une chose que je connais : les octets (« j'ai compris », 21 déc.), « sa propre case » contre « une flèche » pour `mut` et `&mut`, le trajet de `"Léo"` (« omg j'ai compris pourquoi ça marche », 22 déc.), le livre et le marque-page (24 déc.).
- Une image qui revient d'une notion à l'autre : le lien de partage, lecteur ou éditeur (20 déc.), le colis pour `Option` (22 déc.).
- Une seule question pour trancher : « possède-t-il quelque chose ailleurs ? » (20 déc.).
- Partir de ma forme longue pour montrer la courte : `match` puis `let...else` (23 déc.), `match` et `insert` puis `entry` (25 déc.).
- Faire écrire la forme longue dans un Rustlings, puis montrer le raccourci sur ma propre version : `match` avec `return Err(er)`, puis `?`. Compris tout de suite. (27 déc.)
- Partir de mon idée ou de mon propre code : `push_str` qui déplace peut-être (21 déc.), la ligne du quiz (19 déc.).
- Comparer une forme nouvelle à un appel de fonction : `length(&journal)`, puis `match &optional_point` (« oh oui merci, j'ai compris »). (26 déc.)

- L'image des portes d'un chemin (`hotel::staff::salary()`) : après un pari raté, quatre sur quatre au suivant. (28 déc.)
- Mes questions de conception pendant le script (« un nouveau fichier ou pas ? ») : répondre avec un avis et son critère, sur un ancien script à moi. (28 déc.)

- Pour un fichier, `mod timer;` relu comme `mod timer { … }`, le module écrit la veille : la réparation suivante était juste. (29 déc.)
- Un générique comparé à un paramètre de fonction, et « fabriquer » contre « utiliser » : « ah mais what c'était si simple, donc T veut dire type ». (29 déc.)
- Réécrire la forme courte en forme longue : `fn append_bar(self) -> Self` relu comme `fn append_bar(self: String) -> String`, quand `self` me paraissait « mystique ». (30 déc.)
- Attendre ma remarque pour montrer un raccourci : « ça m'a l'air étrange de devoir faire une nouvelle var », puis `mut self`. (30 déc.)
- « Tu es le compilateur, tu ne vois que la signature » (corps caché) : j'ai trouvé seul pourquoi `'a` existe, avant de voir l'écriture. Tous les paris suivants justes. (31 déc.)
- `<'a>` présenté comme `<T>`, morceau par morceau dans un tableau : `lifetimes1` à `3` réussis tout de suite. (31 déc.)

**Paris et erreurs**

- Un échauffement avec les bugs que le script du jour peut contenir : je les évite ensuite en l'écrivant. (19 déc.)
- Faire retomber dans un ancien piège : réparé grâce à mon propre devlog (`let` dans une boucle). (19 déc.)
- Lire les flèches du message : E0597 compris comme ça. (20 déc.)
- Trier les erreurs du compilateur (normales, faciles, bloquante) avant de chercher. (23 déc.)
- Un pari sur mon propre code : ajouter un variant à mon script (`Paused`), tout juste. (23 déc.)
- Le vrai message du compilateur après chaque pari, puis un nouvel exemple : le suivant est presque toujours juste. (17 au 26 déc.)
- Un programme cassé à réparer quand deux paris ont raté : `transfer` (25 déc.), `clinic`, « très chouette de revoir ça » (28 déc.). Réparés du premier coup.
- Une question précise sur une erreur (« quel est le type de `li` ? », « qui possède le contact ? ») : je trouve seul, même la suivante. (23 et 26 déc.)
- Un bug sans erreur visible, puis un nouveau cas à chaque correction proposée : le héros qui paie une potion refusée, puis l'armure gratuite. La règle « vérifier, puis modifier » était dans `cafe` ensuite, sans rappel. (27 déc.)
- Me laisser essayer ma mauvaise idée (`Vec` de `HashMap`) : « c'est nul et complexe je viens de comprendre ». (26 déc.)
- Après trois réponses ratées sur le papier, passer au terminal, une correction à la fois : `content` trouvé en dix minutes, avec une seule précision (« rien à convertir »). (29 déc.)
- Trois lignes courtes à trier, sur une seule idée (`self.score`, `self.name`, `&self.name`) : tout juste, alors que la même idée ratait dans un exemple plus long. (29 déc.)
- Après deux paris ratés sur `&impl Playable`, l'image de l'offre d'emploi (« cherche quelqu'un qui a le permis »), une pause, puis un programme à réparer : juste du premier coup, « très chouette, j'ai bien compris ». (30 déc.)
- Une question sur ma struct plutôt que sur l'erreur (« à combien d'endroits l'état actuel est-il rangé ? ») : « aaaah oui, j'ai juste besoin de history en fait ». (30 déc.)
- Écrire moi-même la fonction qui lit la liste et celle qui la prend, puis parier : tout juste à froid, après quatre séances ratées à l'oral. (31 déc.)
- Quatre lignes à trier sur `&impl Shippable`, après un pari raté : quatre sur quatre. (31 déc.)
- Quand je tourne en rond, nommer ce que je crois sans le dire (« il faut signer le trait pour avoir une méthode »), avec une preuve dans mon propre code (`light` n'est dans aucun trait) : débloqué au message suivant. (31 déc.)
- Partir de ma question (« on renvoie un nouveau `&str`, non ? ») pour le pari suivant, puis trois fonctions à trier après ma mauvaise raison : trois sur trois. (31 déc.)
- Après deux explications ratées sur `match &x`, le comparer au `for x in &liste` que je maîtrise, puis un programme à réparer : juste du premier coup. (1er janv.)
- Comparer ma ligne refusée à une ligne que j'avais jugée juste une heure plus tôt (`clean(text: &str)` et `name(self)`) : « ahhhhh j'ai mis des self au lieu de &self ». (1er janv.)

**Scripts**

- Un mini-trait de mémoire en ouverture (`plant` : un trait, un type, une fonction) : réussi sans aide en 8 min, « j'ai adoré cet exo », « je vois beaucoup mieux comment les utiliser ». Mon idée pour aller plus loin : ajouter ensuite un deuxième type qui signe le trait. (31 déc.)
- Une seule vérification en 3 étapes, pour la notion du jour ; « refaire » peut être un exercice Rustlings. (20 déc.)
- Un cas limite qui sert d'exercice à la notion suivante : `fail` après « terminé », puis `if let`. (23 déc.)
- Un `main` de jeu imposé et la sortie attendue, tout le reste à concevoir : « très chouette » (22 déc.), `quests` « mon exo préféré je pense », « c'est tellement cool » (23 déc.), `hangman` (24 déc.), `contacts` (26 déc.), `cafe` « j'ai vraiment adoré », « l'utilisation des enums avec error c'est trop bien » (27 déc.).
- Un cas limite sans la correction : je trouve et corrige à chaque fois (virer 50 avec 10 €, l'élève qui progresse, `o` proposé deux fois, deux « Ada »). (21 au 26 déc.)
- Plusieurs petits scripts sur une même notion : cinq aides la veille, aucune pour `download`. (23 déc.)
- Une consigne qui décrit un comportement sans dire quel outil prendre : trois `self` justes, « très gratifiant ». (21 déc.)
- Refaire à froid (`thermostat`, 21 déc.), prolonger un script plusieurs jours après avec la même sortie comme preuve (`quests`, 24 déc.).
- Deux scripts presque pareils où un seul mot de la consigne change le choix (l'ordre) : j'ai trouvé la règle moi-même. (26 déc.)
- La syntaxe nouvelle dans un pari ou un tableau avant l'exercice : « c'était très bien » (21 déc.), `.remove()` (26 déc.).
- Une consigne gardée dans un fichier, reprise seul plus tard : `chat_log` fini en 40 min sans aide, avec une erreur de `.len()` trouvée en regardant la sortie. (31 déc.)
- Un cas limite tiré du français (l'espace avant les deux-points) : j'ai pensé seul à `trim`, il restait à trouver où. (31 déc.)

**Mes retours** : jour 9 « bonne séance, j'y vois plus clair » (20 déc.) ; jour 10 « très très bonne séance, j'ai tout compris » (21 déc.) ; jours 11 et 12 « très bonne séance, j'ai beaucoup aimé » (21-22 déc.) ; jour 13 « très bon cours, j'aime bien » (22 déc.) ; jour 14 « j'ai vu beaucoup de trucs aujourd'hui, c'était chouette » ; jour 15 « trop bien » (23 déc.) ; jour 16 « je comprends beaucoup mieux tout, je pense » (24 déc.) ; jour 17 « très bien comme d'hab » (25 déc.) ; jour 18 « très bonne séance », « j'ai beaucoup aimé le script » (26 déc.) ; jour 19 « c'était super », mais « pas très en forme », des « erreurs bêtes », et « j'ai quand même bien réussi le dernier script » (26 déc.) ; jour 20 « pas focus », en faisant autre chose à côté, « mais c'était vraiment super cool », « rien ne m'a agacé, c'était parfait » (27 déc.) ; jour 21 « très très chouette comme programme » pour `escape`, « c'est pas grave si c'est long à faire », puis « omg j'ai réussi » (28 déc.) ; jour 22 « vraiment une chouette séance comme d'hab », « j'ai beaucoup aimé le script » (`settings`, plus court, « mais parfois c'est bien d'en avoir un long aussi »), « un peu de mal à comprendre » après une courte nuit, « mais maintenant j'ai tout compris » (29 déc.) ; jour 23 « bonne », et deux idées : un gros script les jours de révision, et une durée estimée par l'agent pour mieux tenir les 2 h (30 déc.) ; jour 24 « c'est vraiment incroyable les traits », « pas de points négatifs » (31 déc.) ; jour 25 « c'était vraiment très bien », « rien ne m'a agacé » (31 déc.) ; jour 26 « j'adore faire ce script qui rassemble tout, c'est super chouette » (`arena`), « aucun point négatif » (1er janv.).

## Ce qui ne marche pas

- **Une consigne qui laisse éviter la notion** : quatre fois (`&` et `trim()`, `peut_contenir`, `price_to_pay`, `print_last`). (20 au 23 déc.)
- **Une question ou une consigne ambiguë** : « combien de textes existent » (19 déc.), « dernier retrait » (22 déc.), deux structs pas annoncées dans `quests` (23 déc.), « les notes d'un élève » (26 déc.). Dire « au total » ou « en même temps », « un seul » ou « plusieurs ».
- **Une remarque ou une précision sans exemple** : « pas compris, tu voudrais faire comment ? » (23 déc.), « traite ce cas au début » (24 déc.), « cette phrase n'a pas de sens ? » (26 déc.).
- Une vérification en 3 étapes pour chaque petit morceau (`trim`, `parse`, crate). (18 déc.)
- Me faire expliquer une faute d'inattention, ou `\n` que je connais depuis Python : ça m'agace. (18 et 21 déc.)
- Une révision qui se limite au script : trop courte. (19 déc.)
- Me faire redire ce que j'ai déjà montré : « j'ai déjà expliqué 10 fois » (22 déc.) ; trois relances alors que l'idée était là (21 déc.).
- Les exemples artificiels : « tu le coupes exprès ». (21 déc.)
- Deux formes qui se ressemblent le même jour (`if let` et `let...else`) : « wow c'est compliqué », « je n'ai pas tout compris ». (23 déc.) Pareil pour move, `Copy` et les liens : « ça devient compliqué ». (20 déc.)
- Le script « refaire seul » sur une notion vue une seule fois dans un pari. (22 déc.)
- Des mots inexacts de Claude : « caractères » pour `.len()` (20 déc.), « variante » (22 déc.), « la map » au lieu de `self.contacts` (26 déc.).
- Dire « la case existe encore » avant « ça ne compile pas » : j'en ai déduit que ça compilait. (20 déc.)
- Me proposer un autre programme au milieu d'un Rustlings : « je ne vais pas changer de truc en plein rustling ». Finir l'exercice d'abord. (26 déc.)
- Expliquer une étourderie comme une confusion : pour un `else` de trop, « j'avais pas vu le else ». Montrer le mot, sans théorie. (26 déc.)
- Dérouler une boucle à la main quand je suis fatigué : « comment faire ? ». Afficher chaque `pop()` avec `{:?}` allait mieux. (26 déc.)
- Une fonction d'exemple aux noms flous (`book`, `free`), sans dire qu'elle est écrite en entier : « que fait la fonction book ? ». Le dire, et choisir des noms évidents. (27 déc.)
- Un `main` imposé dont la sortie cache un bug : dans `cafe`, `+` au lieu de `*` donnait quand même 13 €. Pour moi, ce n'est pas grave, c'était ma faute ; Claude choisira quand même des nombres où une erreur de calcul se voit. (27 déc.)
- « Lire le texte » sans dire que cette fonction ne connaît pas la carte : elle a aussi vérifié le stock, d'où `DevError`. (27 déc.)
- Me faire découper un programme que je n'ai pas écrit : « ça me paraît bizarre, je ne vois pas trop le but ». Dire à quoi sert la notion **avant** l'exercice, et partir de mon code. (28 déc.)
- Me faire choisir des fichiers sans m'avoir dit comment on découpe en Rust : j'ai découpé par moments (`init`, `setup`, `play`). Le critère donné ensuite (« seul, il ne veut rien dire ») était faux, je l'ai démonté. (28 déc.)
- Un jeu trop gros pour le temps restant : `escape`, lancé à 1 h 10 de séance, à moitié fait à la fin, et « je suis lent ». Pour moi, ce n'est pas grave : un long programme qui me plaît peut continuer le lendemain. Mais aussi « un peu trop long », « pas encore totalement le niveau pour faire un truc propre » : prévoir des étapes qui marchent chacune (`ouvrir`, puis le code, puis les objets). (28 déc.)
- Une règle visible seulement dans la sortie attendue : j'ai cru qu'il fallait nommer l'objet pour ouvrir la porte. L'écrire dans la consigne. (28 déc.)
- Des durées annoncées trop courtes : « 20 à 30 min » en ont duré 45. (23 déc.)
- Deux difficultés dans la même question : `T` et « pas de trou » (`fn content(&self) -> T`). Trois ratés de suite, alors que chacune seule passe. Et un code de départ avec `-> String` m'a fait croire qu'il fallait convertir `T` en `String`. (29 déc.)
- Laisser un message trompeur du compilateur sans prévenir : dans `generics1`, il propose `Vec<T>`, à ne pas recopier. (29 déc.)
- Créer les projets à ma place : je veux taper `cargo new` moi-même. (29 déc.)
- Une forme nouvelle, puis tout de suite un pari où tout est refusé : « wow, j'ai un peu de mal à visualiser ». Me la faire d'abord utiliser une fois quand ça marche. (30 déc.)
- Me renvoyer vers un fichier pour copier le `main` : « dis-moi ce que je dois copier ». Le mettre directement dans le message. (30 déc.)
- Un cas limite de conception (`garden.light(&balcony)`) sans dire ce qui cloche : je ne voyais pas le but, et j'ai cherché à remplir le contrat (`Option`, erreur, `panic!`, nom vide) pendant cinq messages. Dire d'abord ce qu'on veut obtenir : « cette ligne doit être refusée ». (31 déc.)
- « Mets le bloc en commentaire » : j'ai commenté une seule méthode. Montrer le bloc avec `/*` et `*/`. (31 déc.)
- Trois nouveautés à la suite en fin de séance (`dyn`, `Box`, `map_err`) : « pas sûr de tout comprendre », « pas trop envie d'explications ». Une seule, ou garder les autres pour la fois suivante. (31 déc.)
- « Qui possède le texte renvoyé ? » : « comment ça ? ». Donner un exemple de réponse, ou « celui qui appelle ou la fonction ? ». (31 déc.)
- Un exemple avec deux changements à la fois (la struct commune **et** les méthodes dans le trait) : « je ne comprends pas bien ton exemple », « trop bizarre ». Un seul changement par étape, et dire dans quel fichier. (1er janv.)
- Une méthode inconnue (`is_some`) dans un code du petit test : je n'ai pas su si le piège était là. Relire chaque code du test avec cette question. (1er janv.)
- Relancer la pause quand j'ai déjà dit « je finis d'abord » : le dire une fois, puis me laisser finir. (1er janv.)
- Un rangement lancé à 30 min de la fin : il en a duré 45, et on a dépassé l'heure de départ. (1er janv.)
- « Elle sait seulement enlever des PV », pour critiquer un **nom** : j'ai changé le code (`saturating_add`), et les attaques soignaient. Pour un nom, donner directement le nouveau. (1er janv.)
- Donner un script de 45 min sans savoir si j'avais le temps : ma question du début (« dois-tu partir ? ») était restée sans réponse, il fallait la reposer avant. (31 déc.)

## À essayer

- Une faute de frappe : montrer le message du compilateur et passer à la suite. Les petites corrections : toutes dans une seule demande, et Claude relance lui-même. (18 déc.)
- Une question de vérification compare avec un cas déjà vu (« comme `pseudo` tout à l'heure »). (20 déc.)
- Corriger un mot de vocabulaire en donnant tout de suite la raison. (19 déc.)
- Des questions de conception comme « demander ou faire », ou le nom écrit deux fois, que je soulève seul. (22 et 26 déc.)
- Séance où je fais autre chose en même temps : proposer plus tôt de noter « en cours » et de reprendre après. (27 déc.)
- Les paris : le moment (refusé ou panic) est maintenant juste, c'est « résultat faux » que je rate. Me faire suivre les valeurs ligne par ligne, puis demander « est-ce que c'est vrai ? ». (27 déc.)
- Les constantes : je les oublie « à chaque fois ». Une seule question en fin de script : « quels nombres ont un sens ? » (19 et 26 déc.)
- J'ai peur de ne pas pouvoir ressortir toutes les notions (jour 9, puis 23 déc.) : régulièrement, un petit script qui en mélange plusieurs anciennes, sans notes puis avec. Premier essai avec `contacts`, réussi avec quelques aides sur `find` et `remove`. (26 déc.)
- Prolonger `quests`, `hangman` ou `contacts` plutôt que repartir de zéro (mais pas au jour 21 : après `cafe`, j'ai demandé du neuf, 27 déc. ; pareil après `escape`, 28 déc.) ; refaire passer les enums dans les scripts suivants. (22 au 26 déc.)
- Rustlings s'ouvre sur `quiz2` : choisir le bon exercice dans la liste (`l`, puis `c`). (25 déc.)
- Demander mon heure de départ au début, et choisir la taille du script avec. (28 déc.)
- Agent `exercise-checker` : lui donner la consigne de chaque script et la notion, sans la solution, avant de me la montrer, si possible pendant que je fais autre chose. Claude trie ses remarques. Essai des jours 15 à 18 : deux vrais défauts trouvés dans `hangman`, deux petits dans `contacts`, un oubli dans `word_count`, une façon d'éviter la notion dans `hero`, un message illisible du compilateur évité dans `cafe` (mais pas le total qui cachait un bug). « C'est trop bien » (26 déc.). Utile pour les consignes longues : on le garde. Il ne voit pas les questions courtes, que Claude doit relire lui-même. (26 déc.)
- `T: Playable` ressemble à `impl Playable` : pas le même jour, seulement quand `impl` est solide. (30 déc.)
- Avant une notion nouvelle, me demander ce que j'en sais déjà, puis passer le temps sur ce qui manque. Repris du projet maths. (31 déc.)
- Une pause proposée au changement de notion (50 min) plutôt qu'à l'heure pile. (31 déc.)
- `map_err` et `Box<dyn …>` : y revenir en début de séance, un seul à la fois, sur `cafe` ou `fireworks`. (31 déc.)
- Gros programmes : je propose le plan, Claude le questionne (mon idée, règle dans `CLAUDE.md`). Premier essai : le carnet de dépenses. (2 janv.)
