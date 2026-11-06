import os

from lskdb import connect as _connect

host = os.environ.get("DB_HOST", "10.20.4.15")
password = os.environ["DB_PASSWORD"]


def connect():
    return _connect(host=host, user="track_rw", password=password)
