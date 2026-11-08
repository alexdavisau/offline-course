+++
key = "collisions"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Your answer"
question = "Ana Lima's team will sign each release of the tracking app: a hash of the release file is signed, so the drivers' phones can tell a genuine release from a swapped one. Which hash should the signature be made over?"
hint = "speed and popularity aren't what matter here. What would let an attacker swap the file?"

[[check.items.options]]
text = "MD5: it's the fastest of the three"
why = "Speed doesn't help a signature, and MD5 collisions can be made in seconds: an attacker could prepare a harmless release and a harmful one with the same MD5."

[[check.items.options]]
text = "SHA-1: it's still built into many tools"

[[check.items.options]]
text = "any of them: two different files can never share a hash"
why = "Every hash has collisions, because there are far more possible files than hashes. What matters is whether anyone can find one, and for MD5 and SHA-1 people can."

[[check.items.options]]
text = "SHA-256: nobody has yet found a collision for it"
correct = true
why = "Nobody has found a SHA-256 collision, so a signature over it can't be moved to a different file with the same hash."
+++
# Collisions

## Concept

A **collision** is two different inputs that give the same hash. Collisions must exist: a SHA-256 is 64 hex characters, but there are endlessly many possible files. A hash is safe to rely on as long as nobody can **find** a collision.

- **MD5** (32 hex characters) and **SHA-1** (40) are broken: researchers can make two files with the same hash on purpose. So they're retired for **digital signatures** and certificates, where an attacker could get one file signed and swap in the other.
- **SHA-256** and the rest of the SHA-2 family, and **SHA-3**, have no known collisions, so they're the choice wherever someone might cheat.

MD5 still turns up as a quick check against accidental damage, where nobody is trying to fool it.

## Example

A community radio station copies its night's recordings to a backup drive, and checks each copy's MD5 against the original's to catch a file damaged in copying.

That's fine: a faulty cable doesn't craft collisions. If the station published those hashes so listeners could tell its genuine recordings from fakes, MD5 would be the wrong choice.

## Try it

Read the question, pick an answer, then press **Check**. Press **Reset** to clear your pick.

## Check

One question, four options. SHA-256 is the only right pick: a signature needs a hash nobody can find collisions in. "Any of them" is the tempting trap (every hash has collisions; what matters is whether they can be found). MD5 (fast, broken) and SHA-1 (common, broken) fail.
