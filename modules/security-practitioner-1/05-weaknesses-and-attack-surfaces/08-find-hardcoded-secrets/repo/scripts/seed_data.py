"""Loads sample depots into a fresh test database."""
from lskdb import connect

db = connect(host="10.20.9.5", user="seed", password="tundra-copper-44")
for depot in ("SYD", "MEL", "BNE"):
    db.execute("INSERT INTO depots (code) VALUES (?)", (depot,))
