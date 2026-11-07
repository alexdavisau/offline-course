#!/usr/bin/env python3
"""gen.py: Security practitioner's generated fixtures (course plan section 29).

Dev only: it isn't shipped, and no check ever runs it. It writes the fixture
files below into modules/security-practitioner-N, as plain text that is
committed. Everything is deterministic: a small LCG, never Python's random, so
a newer Python can't change a fixture.

Usage, from the repository root:

    python3 tools/fixtures/security-practitioner/gen.py           # write everything
    python3 tools/fixtures/security-practitioner/gen.py --check   # exit 1 on any drift
    python3 tools/fixtures/security-practitioner/gen.py --facts   # print the planted facts

tests/security_practitioner_python.rs runs --check.

Part 1, Hashes, salts and MACs:

- hash-the-files: firmware/*.bin (four files of about 2 KB, ASCII content) and
  manifest.txt (sha256sum's form: hash, two spaces, name). Planted: one
  published hash differs from its file's real hash in the middle only, so its
  first 8 and last 4 characters still match.
- stretch-the-store and password-store: kdf.py, the course's pure-Python
  PBKDF2-HMAC-SHA256 (the sandbox's Python has no hashlib.pbkdf2_hmac).
- password-store: store.txt, one name:record line per member of staff. Planted:
  six old records (unsalted SHA-256 hex), Joy's and Kenji's identical because
  they share a password, and two new ones (pbkdf2$10000$<salt>$<hash>).

Part 1, Weaknesses and attack surfaces:

- find-hardcoded-secrets: repo/ (25 small files of Larkspur code) and
  check-data/repo/ (10 files the learner never sees). Planted: five leaks in
  each (Larkspur keys, lsk_live_ or lsk_test_ plus exactly 24 letters or
  digits, some with capitals; written-in passwords with spaces, none or tabs
  round the =) and three decoys in repo/ (a password read from os.environ, a
  comment naming the prefix with no key, a 23-character near miss).
  check-data/want.sh holds the planted paths and the probe lines check.sh
  tries the learner's pattern on. Every likely pattern mistake is asserted to
  give a different answer on one of the two folders.
- attack-surface-review: inventory.csv, ports.txt and approved.txt, and
  check-data/ (another month's exports) with want.sh holding the right lists
  and what each likely mistake gives instead, for runs a and b. Planted: a
  support_ends of 2026-11-02 and one of 2026-11-03 (today, so not ended),
  empty owners and managed = no, a host named after an approved service
  (dns-01, with port 80), a host with two unapproved ports, an approved
  service on a non-standard port.

To add a chapter: write a function like part1_hashes() that calls write(), and
add it to CHAPTERS.
"""

import hashlib
import os
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__)))))
FILES = {}  # path relative to the repository root -> text
FACTS = []  # lines for --facts


class Lcg:
    """Numerical Recipes' 32-bit LCG: the same numbers on every Python."""

    def __init__(self, seed):
        self.s = seed & 0xFFFFFFFF

    def next(self):
        self.s = (1664525 * self.s + 1013904223) & 0xFFFFFFFF
        return self.s >> 8

    def below(self, n):
        return self.next() % n

    def pick(self, items):
        return items[self.below(len(items))]

    def hex(self, n):
        return "".join("0123456789abcdef"[self.below(16)] for _ in range(n))


def write(path, body):
    FILES[path] = body


def text(lines):
    return "".join(line + "\n" for line in lines)


# ---------------------------------------------------------------------------
# kdf.py: the learner's starter, word for word. Its function is also the one
# this generator uses for the new records, so the two can't disagree.
# ---------------------------------------------------------------------------

KDF = '''"""Key stretching for this course: PBKDF2 with HMAC-SHA256.

The course's Python has no hashlib.pbkdf2_hmac, so this file does the
same job in plain Python. It gives exactly the bytes that
hashlib.pbkdf2_hmac("sha256", password, salt, iterations) gives.
Real code uses the library (or bcrypt, scrypt or Argon2), not a copy
like this one. You don't need to change this file: import it.
"""

import hashlib
import hmac


def pbkdf2_sha256(password, salt, iterations):
    """Stretch password with salt, repeating the work iterations times.

    password and salt can be text or bytes; text is turned into UTF-8
    bytes first. Gives back 32 bytes: use .hex() on them for text.
    """
    if isinstance(password, str):
        password = password.encode()
    if isinstance(salt, str):
        salt = salt.encode()
    if iterations < 1:
        raise ValueError("iterations must be at least 1")
    keyed = hmac.new(password, digestmod=hashlib.sha256)

    def mac(data):
        h = keyed.copy()
        h.update(data)
        return h.digest()

    block = mac(salt + b"\\x00\\x00\\x00\\x01")
    result = int.from_bytes(block, "big")
    for _ in range(iterations - 1):
        block = mac(block)
        result ^= int.from_bytes(block, "big")
    return result.to_bytes(32, "big")
'''


def kdf_function():
    scope = {}
    exec(compile(KDF, "kdf.py", "exec"), scope)
    return scope["pbkdf2_sha256"]


# ---------------------------------------------------------------------------
# Part 1, Hashes, salts and MACs
# ---------------------------------------------------------------------------

SP1 = "modules/security-practitioner-1"
CH2 = SP1 + "/02-hashes-salts-and-macs"

FIRMWARE = ["handheld.bin", "dock-reader.bin", "cold-room.bin", "label-printer.bin"]
TAMPERED = "cold-room.bin"

WORDS = ["harbour", "copper", "lantern", "meadow", "pallet", "willow", "granite", "kestrel",
         "saffron", "tundra", "ember", "quarry", "juniper", "orbit", "falcon", "marble"]
# Six old records (before the upgrade) and two new (Sam and Rosa joined since).
STAFF_OLD = ["ben", "joy", "kenji", "lucia", "nadia", "tom"]
STAFF_NEW = ["sam", "rosa"]
SHARED = ("joy", "kenji")  # one password, two identical old records


def firmware_file(rng, device):
    """About 2 KB of ASCII: a header and hex blocks, like a firmware image's dump."""
    lines = [f"LSK-FW {device} build 3.{rng.below(9)}.{rng.below(20)}",
             "vendor: Larkspur Freight devices",
             "format: hex blocks, 32 bytes per line"]
    for i in range(30):
        lines.append(f"{i * 32:06x} {rng.hex(64)}")
    lines.append("end")
    return text(lines)


def password(rng):
    return f"{rng.pick(WORDS)}-{rng.pick(WORDS)}-{rng.below(90) + 10}"


def part1_hashes():
    rng = Lcg(801)
    lesson = CH2 + "/04-hash-the-files"
    manifest = []
    for name in FIRMWARE:
        body = firmware_file(rng, name[:-4])
        write(f"{lesson}/firmware/{name}", body)
        digest = hashlib.sha256(body.encode()).hexdigest()
        if name == TAMPERED:
            # The published hash differs in the middle only: its first 8 and
            # last 4 characters are the file's own.
            middle = "".join("0123456789abcdef"[(int(c, 16) + 7) % 16] for c in digest[28:36])
            published = digest[:28] + middle + digest[36:]
            assert published[:8] == digest[:8] and published[-4:] == digest[-4:]
            assert published != digest
            FACTS.append(f"hash-the-files: {name} real {digest}, published {published}")
        else:
            published = digest
        manifest.append(f"{published}  {name}")
    write(f"{lesson}/manifest.txt", text(manifest))
    FACTS.append(f"hash-the-files: the mismatch is {TAMPERED}")

    write(CH2 + "/08-stretch-the-store/kdf.py", KDF)
    write(CH2 + "/11-password-store/kdf.py", KDF)

    stretch = kdf_function()
    lines = []
    passwords = {}
    for name in STAFF_OLD:
        pw = password(rng)
        if name == SHARED[1]:
            # Planted: Kenji chose the same password as Joy, so their old records
            # are identical (the salts lesson's question says so).
            pw = passwords[SHARED[0]]
        passwords[name] = pw
        lines.append(f"{name}:{hashlib.sha256(pw.encode()).hexdigest()}")
        FACTS.append(f"password-store: {name} (old) {pw}")
    for name in STAFF_NEW:
        pw = password(rng)
        salt = rng.hex(32)
        lines.append(f"{name}:pbkdf2$10000${salt}${stretch(pw, salt, 10000).hex()}")
        FACTS.append(f"password-store: {name} (new) {pw}")
    write(CH2 + "/11-password-store/store.txt", text(lines))


# ---------------------------------------------------------------------------
# Part 1, Weaknesses and attack surfaces
# ---------------------------------------------------------------------------

CH5 = SP1 + "/05-weaknesses-and-attack-surfaces"
SECRETS = CH5 + "/08-find-hardcoded-secrets"
REVIEW = CH5 + "/11-attack-surface-review"

ALNUM = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789"
LOWER_ALNUM = "abcdefghijklmnopqrstuvwxyz0123456789"
# Nothing in a fake key may look like the start of a real provider's token
# (course plan section 31, item 7), or spell a word that confuses the reader.
KEY_BANNED = ("akia", "xox", "ghp", "gho", "sk", "pk", "rk", "live", "test", "key")


def key_body(rng, n, capitals):
    """n letters and digits: with capitals (3 or more) or lower case only."""
    alphabet = ALNUM if capitals else LOWER_ALNUM
    while True:
        s = "".join(alphabet[rng.below(len(alphabet))] for _ in range(n))
        if sum(c.isdigit() for c in s) < 3 or sum(c.isalpha() for c in s) < 3:
            continue
        if capitals and sum(c.isupper() for c in s) < 3:
            continue
        if any(b in s.lower() for b in KEY_BANNED):
            continue
        return s


# The pattern find-hardcoded-secrets asks for, and the mistakes its check
# names, in Python's re (the same meaning as grep -E for these).
SECRET_RE = r'lsk_(live|test)_[A-Za-z0-9]{24}|password[ \t]*=[ \t]*"'
SECRET_MISTAKES = {
    "no capitals": r'lsk_(live|test)_[a-z0-9]{24}|password[ \t]*=[ \t]*"',
    "{23,}": r'lsk_(live|test)_[A-Za-z0-9]{23,}|password[ \t]*=[ \t]*"',
    "+": r'lsk_(live|test)_[A-Za-z0-9]+|password[ \t]*=[ \t]*"',
    "*": r'lsk_(live|test)_[A-Za-z0-9]*|password[ \t]*=[ \t]*"',
    "no quote": r'lsk_(live|test)_[A-Za-z0-9]{24}|password[ \t]*=',
    "live only": r'lsk_live_[A-Za-z0-9]{24}|password[ \t]*=[ \t]*"',
    "one space": r'lsk_(live|test)_[A-Za-z0-9]{24}|password = "',
    "spaces only": r'lsk_(live|test)_[A-Za-z0-9]{24}|password *= *"',
    "one optional space": r'lsk_(live|test)_[A-Za-z0-9]{24}|password[ \t]?=[ \t]?"',
    "line start": r'lsk_(live|test)_[A-Za-z0-9]{24}|^password[ \t]*=[ \t]*"',
}


def scan(files, pattern):
    """The paths whose text matches pattern somewhere, sorted (grep -rlE)."""
    import re
    rx = re.compile(pattern)
    return sorted(p for p, body in files.items() if any(rx.search(l) for l in body.splitlines()))


def secrets_repos():
    rng = Lcg(805)
    live_a = "lsk_live_" + key_body(rng, 24, True)
    test_a = "lsk_test_" + key_body(rng, 24, False)
    map_a = "lsk_test_" + key_body(rng, 24, True)
    near_a = "lsk_test_" + key_body(rng, 23, True)
    live_b = "lsk_live_" + key_body(rng, 24, True)
    test_b = "lsk_test_" + key_body(rng, 24, False)
    near_b = "lsk_live_" + key_body(rng, 23, True)

    a = {
        "README.md": text([
            "# Larkspur parcel tracking", "",
            "The tracking site and its booking API, built by Ana's team.", "",
            "- `app/`: the Python app",
            "- `config/`: settings for each environment",
            "- `scripts/`: deploy, backup and seed scripts",
            "- `web/`: templates and static files",
            "- `tests/`: the test suite", "",
            "Secrets come from the environment or the vault: see docs/setup.md."]),
        "Makefile": text(["test:", "\tpython3 -m pytest tests", "", "run:", "\tpython3 -m app.main"]),
        "requirements.txt": text(["lskweb==2.4.1", "lskdb==1.9.0", "pdfgen==3.1.0"]),
        "CHANGES.md": text([
            "# Changes", "",
            "## 2.4.0 (2026-10-20)", "",
            "- A booking slot is held while the customer pays.",
            "- Error pages show a reference number, not the error.", "",
            "## 2.3.2 (2026-09-30)", "",
            "- Text messages for parcels out for delivery."]),
        "app/__init__.py": text(['"""Larkspur parcel tracking app."""']),
        "app/main.py": text([
            "from app.db import connect", "from app.routes import register", "", "",
            "def create_app():", "    return register(connect())"]),
        "app/routes.py": text([
            "from app.booking import book_slot", "from app.tracking import find_parcel", "", "",
            "def register(db):", "    return {",
            '        "/track": lambda ref: find_parcel(db, ref),',
            '        "/book": lambda slot, who: book_slot(db, slot, who),', "    }"]),
        "app/tracking.py": text([
            "def find_parcel(db, ref):", '    """The latest scan of parcel ref, or None."""',
            '    rows = db.query("SELECT depot, status, scanned_at FROM scans "',
            '                    "WHERE ref = ? ORDER BY scanned_at DESC LIMIT 1", (ref,))',
            "    return rows[0] if rows else None"]),
        "app/booking.py": text([
            "def book_slot(db, slot, customer):",
            '    """Hold the slot and book it in one step, so two customers can\'t both get it."""',
            '    held = db.execute("UPDATE slots SET customer = ? "',
            '                      "WHERE id = ? AND customer IS NULL", (customer, slot))',
            "    return held == 1"]),
        "app/errors.py": text([
            "import logging", "import secrets", "", 'log = logging.getLogger("tracking")', "", "",
            "def handle(error):", "    ref = secrets.token_hex(4)",
            '    log.error("ref %s: %r", ref, error)',
            '    return f"Sorry, something went wrong (ref {ref}).", 500']),
        # Decoy: the password comes from the environment.
        "app/db.py": text([
            "import os", "", "from lskdb import connect as _connect", "",
            'host = os.environ.get("DB_HOST", "10.20.4.15")',
            'password = os.environ["DB_PASSWORD"]', "", "",
            "def connect():",
            '    return _connect(host=host, user="track_rw", password=password)']),
        # Leak: a live key with capitals.
        "app/notify.py": text([
            "from lskweb import post", "",
            'SMS_URL = "https://sms.larkspur-freight.example/send"',
            f'SMS_KEY = "{live_a}"', "", "",
            "def text_customer(phone, message):",
            "    return post(SMS_URL, key=SMS_KEY, to=phone, body=message)"]),
        # Leak: a password with spaces round the =.
        "config/settings.py": text([
            "DEBUG = False", 'DEPOTS = ["SYD", "MEL", "BNE", "PER", "ADL"]', "",
            "# Reporting database (read only)", 'report_user = "reports"',
            'password = "pallet-harbour-71"']),
        "config/logging.ini": text([
            "[logger_tracking]", "level = INFO", "handlers = file", "",
            "[handler_file]", "class = FileHandler", 'args = ("/var/log/tracking/app.log",)']),
        "docs/setup.md": text([
            "# Setting up a development copy", "",
            "1. Copy config/settings.py and fill in your depot.",
            "2. Ask Sam for a test key, and keep it in the vault, not in a file.",
            "3. Set DB_PASSWORD in your environment before you start the app.", "",
            "Keys never go in the code: the deploy script reads them from the vault."]),
        "docs/api.md": text([
            "# Tracking API", "", "GET /track/<ref>", "    The latest scan of a parcel.", "",
            "POST /book", "    Books a dock slot for a customer.", "",
            "Every call sends the caller's key in the Authorization header."]),
        # Leak: a test key, lower case and digits only.
        "scripts/deploy.sh": text([
            "#!/bin/sh", "# Deploys the tracking app and tells the status page.", "set -eu",
            "rsync -a app/ deploy@10.20.4.20:/srv/tracking/app/",
            "curl -s -X POST https://status.larkspur-freight.example/api/deploys \\",
            f'  -H "Authorization: Bearer {test_a}" \\',
            '  -d "service=tracking"']),
        # Decoy: the prefix with no key after it.
        "scripts/backup.sh": text([
            "#!/bin/sh", "# Nightly database backup.",
            "# Never paste an lsk_live_ key here: the backup job reads it from the vault.",
            "set -eu", 'lskdb-dump --out "/backups/tracking-$(date +%Y-%m-%d).sql"']),
        # Leak: a password with no spaces, inside a call.
        "scripts/seed_data.py": text([
            '"""Loads sample depots into a fresh test database."""',
            "from lskdb import connect", "",
            'db = connect(host="10.20.9.5", user="seed", password="tundra-copper-44")',
            'for depot in ("SYD", "MEL", "BNE"):',
            '    db.execute("INSERT INTO depots (code) VALUES (?)", (depot,))']),
        "tests/test_tracking.py": text([
            "from app.tracking import find_parcel", "", "",
            "class FakeDb:", "    def query(self, sql, args):",
            '        return [("SYD", "out for delivery", "2026-11-02T08:15:00+11:00")]', "", "",
            "def test_latest_scan():",
            '    assert find_parcel(FakeDb(), "LF-2041")[1] == "out for delivery"']),
        "tests/test_booking.py": text([
            "from app.booking import book_slot", "", "",
            "class FakeDb:", "    def __init__(self):", "        self.free = True", "",
            "    def execute(self, sql, args):", "        if self.free:",
            "            self.free = False", "            return 1", "        return 0", "", "",
            "def test_second_booking_fails():", "    db = FakeDb()",
            '    assert book_slot(db, 7, "a") and not book_slot(db, 7, "b")']),
        # Decoy: one character short of a key.
        "tests/test_keys.py": text([
            "# One character short on purpose: the app must refuse it.",
            f'TOO_SHORT = "{near_a}"', "", "",
            "def test_short_key_is_short():",
            '    assert len(TOO_SHORT.split("_")[2]) == 23']),
        "web/templates/track.html": text([
            "<!doctype html>", "<title>Track a parcel</title>",
            '<form action="/track" method="get">',
            '  <input name="ref" placeholder="LF-0000">', "  <button>Track</button>", "</form>",
            '<script src="/static/track.js"></script>']),
        # Leak: a test key with capitals, in single quotes.
        "web/static/track.js": text([
            "// Shows a parcel's last scan on the depot map.",
            f"const mapKey = '{map_a}';", "",
            "function showParcel(ref) {",
            "  fetch('/track/' + ref + '?key=' + mapKey)",
            "    .then((r) => r.json())",
            "    .then((scan) => console.log(scan.depot, scan.status));", "}"]),
        "web/static/style.css": text([
            "body { font-family: sans-serif; margin: 2rem; }", "input { font-size: 1.2rem; }"]),
    }
    # The check's own folder of code: other keys and passwords, in shapes the
    # starter's repo doesn't show (a tab round the =, a key with no quote
    # after it, a password name with a prefix), and its own decoys.
    b = {
        "README.md": text(["# Larkspur driver app", "", "The app on the drivers' handhelds."]),
        "app/mailer.py": text([
            'MAIL_URL = "https://mail.larkspur-freight.example/api"',
            f'API_KEY = "{live_b}"']),
        "app/config.py": text(["import os", "", 'password = os.environ.get("APP_PASSWORD", "")']),
        "app/forms.py": text(["def sign_in(request):", '    password = request.form["password"]',
                              "    return password"]),
        "conf/prod.py": text(['HOST = "10.20.7.3"', 'password\t=\t"harbour-ember-58"']),
        "conf/dev.py": text(['HOST = "10.20.7.4"', 'db_password  =  "willow-orbit-12"']),
        "ops/rotate.sh": text(["#!/bin/sh", f"export DRIVER_KEY={test_b}"]),
        "docs/keys.md": text(["A key is lsk_live_ or lsk_test_ and then 24 letters or digits."]),
        "tests/test_auth.py": text([f"NEAR = '{near_b}'  # 23 characters, not a key"]),
        "web/app.js": text(['const password="spruce-quarry-90";']),
    }
    keys = {"live_a": live_a, "test_a": test_a, "map_a": map_a, "near_a": near_a,
            "live_b": live_b, "test_b": test_b, "near_b": near_b}
    return a, b, keys


def part1_weaknesses_secrets():
    a, b, keys = secrets_repos()
    assert len(a) == 25, len(a)
    leaks_a = ["app/notify.py", "config/settings.py", "scripts/deploy.sh",
               "scripts/seed_data.py", "web/static/track.js"]
    leaks_b = ["app/mailer.py", "conf/dev.py", "conf/prod.py", "ops/rotate.sh", "web/app.js"]
    assert scan(a, SECRET_RE) == leaks_a, scan(a, SECRET_RE)
    assert scan(b, SECRET_RE) == leaks_b, scan(b, SECRET_RE)
    # Every mistake the check names finds the wrong files in one folder or
    # the other, so a hidden folder catches what the starter's repo doesn't.
    for name, rx in SECRET_MISTAKES.items():
        assert scan(a, rx) != leaks_a or scan(b, rx) != leaks_b, name
        FACTS.append(f"find-hardcoded-secrets: mistake {name!r} gives {scan(a, rx)} / {scan(b, rx)}")
    for rel, body in a.items():
        write(f"{SECRETS}/repo/{rel}", body)
    for rel, body in b.items():
        write(f"{SECRETS}/check-data/repo/{rel}", body)

    def line_with(files, path, needle):
        (line,) = [l for l in files[path].splitlines() if needle in l]
        return line

    probes = [
        ("probe_live", line_with(b, "app/mailer.py", "API_KEY")),
        ("probe_test", line_with(b, "ops/rotate.sh", "DRIVER_KEY")),
        ("probe_tab", line_with(b, "conf/prod.py", "password")),
        ("probe_tight", line_with(b, "web/app.js", "password")),
        ("probe_near", line_with(b, "tests/test_auth.py", "NEAR")),
        ("probe_prefix", line_with(b, "docs/keys.md", "lsk_live_")),
        ("probe_env", line_with(b, "app/config.py", "password")),
        ("probe_double", line_with(b, "conf/dev.py", "password")),
    ]
    want = ["# Generated by tools/fixtures/security-practitioner/gen.py: do not edit.",
            "# The planted answers for check.sh, sourced from it.",
            "leaks_repo='" + "\n".join(leaks_a) + "'",
            "leaks_check='" + "\n".join(leaks_b) + "'",
            "decoys_repo='app/db.py\nscripts/backup.sh\ntests/test_keys.py'"]
    for name, line in probes:
        assert "'" not in line or name == "probe_near", line
        want.append(f"{name}=" + shell_quote(line))
    write(f"{SECRETS}/check-data/want.sh", text(want))
    FACTS.append("find-hardcoded-secrets: leaks " + ", ".join(leaks_a))
    FACTS.append("find-hardcoded-secrets: check-data leaks " + ", ".join(leaks_b))
    for k, v in keys.items():
        FACTS.append(f"find-hardcoded-secrets: {k} {v}")


def shell_quote(s):
    """s in single quotes for sh, a ' inside written '\\''."""
    return "'" + s.replace("'", "'\\''") + "'"


# attack-surface-review. "Today" is 2026-11-03: a host whose support_ends is
# before it is end of support, and one ending on 2026-11-03 itself isn't.
TODAY = "2026-11-03"
APPROVED = ["ssh", "https", "dns", "smtp"]
INVENTORY_A = [
    ("www", "linux-lts-24", "2029-04-30", "sam", "yes"),
    ("mail", "linux-lts-24", "2029-04-30", "sam", "yes"),
    ("vpn-gw", "gw-os-7", "2028-06-30", "sam", "yes"),
    ("dns-01", "linux-lts-22", "2027-04-30", "sam", "yes"),
    ("booking-api", "linux-lts-24", "2029-04-30", "ana", "yes"),
    ("dock-srv-01", "srvos-2022", "2031-10-14", "sam", "yes"),
    ("dock-srv-02", "srvos-2016", "2027-01-12", "sam", "yes"),
    ("dock-srv-03", "srvos-2022", "2031-10-14", "sam", "yes"),
    ("dock-pc-03", "deskos-10", "2025-10-14", "kenji", "yes"),
    ("dock-pc-07", "deskos-11", "2027-10-12", "kenji", "yes"),
    ("dock-pc-11", "deskos-11", "2027-10-12", "kenji", "yes"),
    ("cold-ctl-1", "ctl-fw-2", "2027-03-31", "lucia", "yes"),
    ("cold-ctl-2", "ctl-fw-1", "2026-11-02", "lucia", "no"),
    ("scan-hh-14", "scanos-7", "2026-11-03", "ben", "no"),
    ("scan-hh-15", "scanos-8", "2028-05-31", "ben", "yes"),
    ("print-syd", "printos-3", "2024-06-30", "", "no"),
    ("print-mel", "printos-5", "2028-02-29", "joy", "yes"),
    ("nas-01", "nasos-6", "2026-01-31", "sam", "yes"),
    ("build-01", "linux-lts-20", "2025-05-31", "ana", "yes"),
    ("kiosk-mel-01", "deskos-11", "2027-10-12", "", "yes"),
    ("hr-lt-12", "deskos-11", "2027-10-12", "nadia", "yes"),
    ("fin-lt-04", "deskos-11", "2027-10-12", "margaret", "yes"),
    ("mon-01", "linux-lts-24", "2029-04-30", "sam", "yes"),
    ("backup-01", "linux-lts-22", "2027-04-30", "sam", "yes"),
]
PORTS_A = [
    ("www", 22, "ssh"), ("www", 443, "https"), ("www", 80, "http"),
    ("mail", 22, "ssh"), ("mail", 25, "smtp"), ("mail", 443, "https"),
    ("vpn-gw", 22, "ssh"), ("vpn-gw", 443, "https"),
    ("dns-01", 22, "ssh"), ("dns-01", 53, "dns"), ("dns-01", 80, "http"),
    ("booking-api", 22, "ssh"), ("booking-api", 443, "https"),
    ("dock-srv-01", 22, "ssh"), ("dock-srv-01", 443, "https"),
    ("dock-srv-02", 22, "ssh"), ("dock-srv-02", 23, "telnet"), ("dock-srv-02", 443, "https"),
    ("dock-srv-03", 22, "ssh"), ("dock-srv-03", 443, "https"),
    ("dock-pc-03", 445, "smb"), ("dock-pc-07", 3389, "rdp"),
    ("cold-ctl-1", 22, "ssh"), ("cold-ctl-1", 443, "https"), ("cold-ctl-2", 5900, "vnc"),
    ("scan-hh-14", 22, "ssh"), ("scan-hh-15", 22, "ssh"),
    ("print-syd", 9100, "raw-print"), ("print-mel", 443, "https"),
    ("nas-01", 443, "https"), ("nas-01", 445, "smb"), ("nas-01", 21, "ftp"),
    ("build-01", 22, "ssh"), ("build-01", 8080, "http-alt"),
    ("kiosk-mel-01", 443, "https"),
    ("mon-01", 22, "ssh"), ("mon-01", 443, "https"), ("mon-01", 161, "snmp"),
    ("backup-01", 22, "ssh"), ("backup-01", 2222, "ssh"),
]
# The check's other month: other hosts, the same edges and traps (a host
# named after an approved service, a host with two unapproved ports).
INVENTORY_B = [
    ("web-02", "linux-lts-24", "2029-04-30", "sam", "yes"),
    ("relay-01", "linux-lts-22", "2027-04-30", "sam", "yes"),
    ("ssh-jump", "linux-lts-24", "2029-04-30", "sam", "yes"),
    ("depot-srv-1", "srvos-2016", "2027-01-12", "sam", "yes"),
    ("depot-srv-2", "srvos-2022", "2031-10-14", "sam", "yes"),
    ("depot-pc-21", "deskos-10", "2025-10-14", "kenji", "yes"),
    ("depot-pc-22", "deskos-11", "2027-10-12", "kenji", "yes"),
    ("freezer-ctl-a", "ctl-fw-2", "2027-03-31", "lucia", "yes"),
    ("freezer-ctl-b", "ctl-fw-1", "2026-11-02", "lucia", "yes"),
    ("hh-30", "scanos-8", "2028-05-31", "ben", "yes"),
    ("hh-31", "scanos-7", "2026-11-03", "ben", "no"),
    ("label-prn-1", "printos-2", "2023-12-31", "", "no"),
    ("label-prn-2", "printos-5", "2028-02-29", "", "yes"),
    ("file-01", "nasos-7", "2028-09-30", "sam", "yes"),
    ("ci-01", "linux-lts-20", "2026-06-30", "ana", "yes"),
    ("kiosk-bne-02", "deskos-11", "2027-10-12", "", "no"),
    ("it-lt-07", "deskos-11", "2027-10-12", "sam", "yes"),
    ("ops-lt-09", "deskos-11", "2027-10-12", "tom", "yes"),
    ("metrics-01", "linux-lts-24", "2029-04-30", "sam", "yes"),
    ("archive-01", "linux-lts-22", "2027-04-30", "sam", "no"),
]
PORTS_B = [
    ("web-02", 22, "ssh"), ("web-02", 443, "https"), ("web-02", 80, "http"),
    ("relay-01", 25, "smtp"), ("relay-01", 22, "ssh"),
    ("ssh-jump", 22, "ssh"), ("ssh-jump", 5900, "vnc"),
    ("depot-srv-1", 22, "ssh"), ("depot-srv-1", 23, "telnet"), ("depot-srv-1", 69, "tftp"),
    ("depot-srv-2", 22, "ssh"), ("depot-srv-2", 443, "https"),
    ("depot-pc-22", 3389, "rdp"),
    ("freezer-ctl-a", 443, "https"), ("freezer-ctl-b", 443, "https"),
    ("hh-30", 22, "ssh"), ("hh-31", 22, "ssh"),
    ("label-prn-1", 443, "https"), ("label-prn-2", 443, "https"),
    ("file-01", 445, "smb"), ("file-01", 443, "https"),
    ("ci-01", 22, "ssh"), ("ci-01", 8080, "http-alt"),
    ("metrics-01", 22, "ssh"), ("metrics-01", 161, "snmp"),
    ("archive-01", 22, "ssh"), ("archive-01", 2222, "ssh"),
    ("relay-01", 53, "dns"), ("kiosk-bne-02", 443, "https"), ("it-lt-07", 22, "ssh"),
]


def review_answers(inventory, ports):
    """The planted answers, and what each likely mistake gives instead."""
    out = {}
    out["eol"] = [h for h, _, d, _, _ in inventory if d < TODAY]
    out["eol_le"] = [h for h, _, d, _, _ in inventory if d <= TODAY]
    out["unmanaged"] = [h for h, _, _, o, m in inventory if o == "" or m == "no"]
    out["unmanaged_no_only"] = [h for h, _, _, _, m in inventory if m == "no"]
    out["unmanaged_blank_only"] = [h for h, _, _, o, _ in inventory if o == ""]
    out["unapproved"] = [f"{h}:{p}" for h, p, s in ports if s not in APPROVED]
    # grep -v with each approved name anywhere in the line, the host included.
    out["unapproved_unanchored"] = [f"{h}:{p}" for h, p, s in ports
                                    if not any(a in f"{h} {p} {s}" for a in APPROVED)]
    lines = out["eol"] + out["unmanaged"] + out["unapproved"]
    hosts = [l.split(":")[0] for l in lines]
    out["count"] = len(set(hosts))
    out["count_lines"] = len(lines)
    out["count_pairs"] = len(set(lines))
    return out


def part1_weaknesses_review():
    for inv, ports in ((INVENTORY_A, PORTS_A), (INVENTORY_B, PORTS_B)):
        assert len({r[0] for r in inv}) == len(inv)
        assert {h for h, _, _ in ports} <= {r[0] for r in inv}
        assert len(set(ports)) == len(ports)
        dates = [r[2] for r in inv]
        assert "2026-11-02" in dates and TODAY in dates  # the edges
    assert len(INVENTORY_A) == 24 and len(PORTS_A) == 40
    a = review_answers(INVENTORY_A, PORTS_A)
    b = review_answers(INVENTORY_B, PORTS_B)
    for r in (a, b):
        # Each mistake gives a different answer, so the check can name it.
        assert r["eol_le"] != r["eol"]
        assert sorted(r["unmanaged_no_only"]) != sorted(r["unmanaged"])
        assert sorted(r["unmanaged_blank_only"]) != sorted(r["unmanaged"])
        assert set(r["unmanaged_no_only"]) & set(r["unmanaged_blank_only"])  # a host twice
        assert r["unapproved_unanchored"] != r["unapproved"]
        assert len({r["count"], r["count_lines"], r["count_pairs"]}) == 3
        hosts = [x.split(":")[0] for x in r["unapproved"]]
        assert len(hosts) != len(set(hosts))  # a host with two unapproved ports
    for key in a:
        if isinstance(a[key], list):
            assert sorted(a[key]) != sorted(b[key]), key
        else:
            assert a[key] != b[key], key

    def inventory_csv(rows):
        return text(["host,os,support_ends,owner,managed"] + [",".join(r) for r in rows])

    def ports_txt(rows):
        return text([f"{h} {p} {s}" for h, p, s in rows])

    write(f"{REVIEW}/inventory.csv", inventory_csv(INVENTORY_A))
    write(f"{REVIEW}/ports.txt", ports_txt(PORTS_A))
    write(f"{REVIEW}/approved.txt", text(APPROVED))
    write(f"{REVIEW}/check-data/inventory.csv", inventory_csv(INVENTORY_B))
    write(f"{REVIEW}/check-data/ports.txt", ports_txt(PORTS_B))

    want = ["# Generated by tools/fixtures/security-practitioner/gen.py: do not edit.",
            "# The planted answers for check.sh, sourced from it: _a for the",
            "# starter's files, _b for check-data's. Lists are sorted with LC_ALL=C."]
    for suffix, r in (("a", a), ("b", b)):
        for key, value in r.items():
            if isinstance(value, list):
                want.append(f"{key}_{suffix}=" + shell_quote("\n".join(sorted(value))))
            else:
                want.append(f"{key}_{suffix}={value}")
    write(f"{REVIEW}/check-data/want.sh", text(want))
    for key, value in a.items():
        FACTS.append(f"attack-surface-review: {key} {value}")
    FACTS.append(f"attack-surface-review: check-data count {b['count']}")


CHAPTERS = [part1_hashes, part1_weaknesses_secrets, part1_weaknesses_review]


def main(argv):
    for chapter in CHAPTERS:
        chapter()
    if "--facts" in argv:
        print("\n".join(FACTS))
        return 0
    drift = []
    for rel, body in sorted(FILES.items()):
        path = os.path.join(ROOT, rel)
        try:
            with open(path, encoding="utf-8", newline="") as f:
                same = f.read() == body
        except FileNotFoundError:
            same = False
        if same:
            continue
        if "--check" in argv:
            drift.append(rel)
        else:
            os.makedirs(os.path.dirname(path), exist_ok=True)
            with open(path, "w", encoding="utf-8", newline="") as f:
                f.write(body)
            print(f"wrote {rel}")
    if drift:
        print("these files differ from the generator's output:\n  " + "\n  ".join(drift))
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
