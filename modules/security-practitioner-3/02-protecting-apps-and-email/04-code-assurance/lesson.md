+++
key = "code-assurance"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Item 1"
question = """Last month a developer's `lsk_live_` key reached the shared repository and sat there for a week before the nightly scan of the repository found it.

Ana wants the next one stopped before it's ever in a commit anyone else can fetch. Which control does that?"""
hint = "when does each check run, and could anyone else fetch the key by then?"

[[check.items.options]]
text = "the same scan of the shared repository, run every hour instead of nightly"
why = "Faster, but the key has still reached the shared repository, and its history keeps it even after the line is deleted."

[[check.items.options]]
text = "secrets scanning in a pre-commit hook on each developer's laptop"
correct = true
why = "The hook runs before each commit is made, so a key in the change stops the commit on the laptop, before anything is pushed."

[[check.items.options]]
text = "static code analysis of each pull request, before anyone reviews it"
why = "A pull request is opened after the code is pushed, and static analysis looks for risky code rather than keys."

[[check.items.options]]
text = "every commit signed with its developer's own key before it's pushed"
why = "A signed commit proves who made it, not what's in it: the key would arrive, signed."

[[check.items]]
label = "Item 2"
question = """The handheld scanners download app updates over the internet from Larkspur's update server. Sam worries that someone who breaks into that server could put a harmful update in place of the real one.

What lets the scanners refuse a swapped update?"""
hint = "if the attacker controls the update server, what can they change there, and what can't they make?"

[[check.items.options]]
text = "a SHA-256 checksum of each update, published on the update server's download page"
why = "Whoever swaps the file on that server can swap the checksum beside it too."

[[check.items.options]]
text = "static code analysis of every release before it's uploaded to the server"
why = "It checks Larkspur's real release, not the file an attacker puts there afterwards."

[[check.items.options]]
text = "secrets scanning of every release's files before they're uploaded"
why = "It keeps keys out of a release; it can't tell a real release from a swapped one."

[[check.items.options]]
text = "code signing, with each scanner checking an update's signature before installing"
correct = true
why = "The private signing key isn't on the update server, so whoever breaks in can't sign a swapped file, and the scanners refuse anything unsigned or changed."

[[check.items]]
label = "Item 3"
question = """Ana wants every pull request checked before review. This week's request for the tracking app adds:

```python
cur.execute("SELECT * FROM parcels"
  " WHERE ref = '" + ref + "'")
```

Which check would flag it while the request is still open?"""
hint = "is the problem in a library, a key, or the team's own lines?"

[[check.items.options]]
text = "static code analysis of the files changed in the request"
correct = true
why = "It reads the changed source without running it and flags `ref` joined into the SQL text, while the change is still under review."

[[check.items.options]]
text = "dependency scanning of the libraries the tracking app imports"
why = "It finds known flaws in other people's libraries, not mistakes in the team's own lines."

[[check.items.options]]
text = "secrets scanning of every commit included in the request"
why = "It finds keys and passwords, and this line has neither."

[[check.items.options]]
text = "a weekly scan of the live tracking site with a web scanner"
why = "Testing the running site is useful, but it happens after the code is released, and it only finds what it manages to trigger."
+++
# Checking code before it ships

## Concept

Three checks catch problems before code reaches anyone:

- **Static code analysis** reads source code without running it (Security basics' **Testing applications**) and flags risky patterns in the team's own code: SQL built by joining in input, input passed to a shell, weak hashing.
- **Secrets scanning** looks for keys, passwords and tokens in files and commits: on each developer's machine before a commit (a **pre-commit hook**), and again on the shared repository when code is pushed. A pushed secret stays in the history, so rotate it (**Find hardcoded secrets**).
- **Code signing** signs each release with the publisher's private key (**Signing with a private key**). Devices check the signature before installing, so a changed or fake release is refused. It proves who made the code and that it's unchanged, not that it's safe.

**Dependency scanning** checks the libraries the code uses against lists of known flaws.

## Example

A community radio station's playout app has this line:

```python
os.system("play " + filename)
```

Static analysis flags it before release: `filename` comes from a listener's upload, so a name such as `song.mp3; rm -rf ~` would **run a second command**. No key is involved, and the code is the station's own, so neither secrets scanning nor dependency scanning would have seen it.

## Try it

Read the three questions, pick an answer for each, then press **Check**. Press **Reset** to clear your picks.

## Check

Three questions, four options each.

| Item | Asks about |
|---|---|
| 1 | Stopping a key before anyone else can fetch it |
| 2 | Letting devices refuse an update swapped on the server |
| 3 | Checking the team's own code in each pull request |

Item 1: secrets scanning in a pre-commit hook is the only right pick: it runs before the commit exists. Scanning the shared repository more often is the tempting trap (the key has already arrived); static analysis of a pull request runs after the push and looks for risky code; a signed commit proves who, not what.

Item 2: code signing, checked by each scanner, is the only right pick: the private key isn't on the server. A checksum on the same page is the tempting trap (whoever swaps the file swaps the checksum); static analysis and secrets scanning check the real release, not the swapped one.

Item 3: static code analysis is the only right pick. Dependency scanning is the tempting trap (it checks other people's libraries); secrets scanning finds keys; a scan of the live site comes after release.
