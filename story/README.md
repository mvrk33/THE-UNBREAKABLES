# Characters

All lines the characters say are in `sets.json`; the words on pages and buttons are in `app/src/forms.rs` and `card.rs`. The pictures come from `tools/fur/`, which writes `art/pets`; both the words and the pictures are built into the app.

| Break | Animals | Superheroes |
|---|---|---|
| Eyes | The Eagle | Farglow, Baron Timeout |
| Walk | The Dog | Jetstride, Daybreak, Baron Timeout |
| Water | The Elephant | Stormwell, Baron Timeout |
| Stretch | The Cat | Skyline, Baron Timeout |

Users choose Animals (the default), Superheroes, or both in turn, on the first page of the tour or in Settings. Characters of the same break take turns, and so do their lines. Baron Timeout (`"break": "any"`) takes every fourth turn of every break, so his lines must fit all four.

## Rules for new lines
1. The plain instruction ("Look far away for 20 seconds") always shows. The character's line sits beside it and never replaces it.
2. Say nothing the app cannot know, such as "you've been sitting for hours".
3. No blame, no ranking, no health promises, and never advice to work through tiredness. "Can't now" always gets a friendly answer.
4. Two lines of text at most, in simple English: many readers have another first language. `cargo test` measures every line at 100% to 200%, and looks for a list of risky words. A person should still read each one.

## A new character
Add a model to `tools/fur/`, a line in `make_pet.py`, an entry in `sets.json`, and what `app/README.md` lists under "The realistic characters".

All characters are our own. Do not add characters, costumes or names that belong to someone else.

## The realistic look

All ten characters have realistic pictures (`art/pets`), made in advance by `tools/fur/`. They come in along the taskbar when their break is due and bring the reminder with them. The six superheroes share one body (`rig.rs`) and one set of moves (`moves.rs`, `cast.rs`); each has a file of its own with face, costume and power. Their powers are part of the pictures. Only the elephant's water is drawn by the app itself.

The eight superheroes of the first version (Long View to Paperweight) are no longer in the app. Their models (`hero.rs`, `commuter.rs`, `paperweight.rs`, `old_powers.rs`) and packs are still in the folders.

The flat drawings in `art/animals` and `art/unbreakables`, made by `tools/draw_sets.py`, are the sketches of the first version (the animals and the eight older heroes). The app does not contain them. The first tries of the six new heroes are not part of the published source.
