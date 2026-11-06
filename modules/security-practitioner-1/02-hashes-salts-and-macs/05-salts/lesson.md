+++
key = "salts"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Your answer"
question = """In Larkspur's old driver-app password store, Joy's and Kenji's records are identical: they chose the same password, and the store keeps a plain SHA-256 of each. Larkspur moves to salted records, with a new random salt for each person.

An attacker steals the new store, salts and all. What does the attacker now face?"""
hint = "the salt is stored right beside the hash. What does it stop, and what doesn't it stop?"

[[check.items.options]]
text = "identical records again: the salt sits beside the hash, so it changes nothing"
why = "The salt is hashed in with the password, so different salts give different hashes, even for the same password. Being stored openly doesn't undo that."

[[check.items.options]]
text = "different records: a ready-made rainbow table is useless, and each password must be guessed on its own"
correct = true
why = "A per-person salt makes every hash unique, so precomputed tables don't match and a shared password doesn't show. Guessing still works, one person at a time."

[[check.items.options]]
text = "different records that can't be guessed at all, because the salts are secret"
why = "Salts aren't secret: the attacker has them. With Joy's salt, a guess at her password can be hashed and compared as before. Making each guess expensive is the next lesson's job."

[[check.items.options]]
text = "identical records, because a salt only changes the hashes of short passwords"
+++
# Salts

## Concept

A stolen store of plain password hashes is easy to attack with a **rainbow table**: hashes of millions of common passwords, worked out in advance. Look a stolen hash up, and if it's there, the password is found in an instant. And two people with the same password have the same hash, so cracking one cracks both.

A **salt** fixes that. It's a random value, made for each person when they set a password, hashed together with the password and stored beside the hash:

- every hash is unique, even for a shared password;
- a table worked out in advance matches nothing, because it was made without these salts.

A salt isn't secret, and it doesn't make one password harder to guess: an attacker with the store can still try guesses against each person's hash, with that person's salt.

## Example

A sports club's old member site stores a plain SHA-256 of each password. Two members chose `password1`, so their records are the same:

| Member | Stored hash |
|---|---|
| ivy | `0b14d501…c94e` |
| raj | `0b14d501…c94e` |

An attacker who cracks one has cracked both, and a rainbow table cracks them in one look-up.

## Try it

Read the question, pick an answer, then press **Check**. Press **Reset** to clear your pick.

## Check

One question, four options. "Different records, each guessed on its own" is the only right pick: per-person salts defeat precomputed tables and hide shared passwords, but don't stop guessing. "Can't be guessed, because the salts are secret" is the tempting trap (salts are stored openly and don't slow guessing). "Changes nothing" and "only short passwords" fail.
