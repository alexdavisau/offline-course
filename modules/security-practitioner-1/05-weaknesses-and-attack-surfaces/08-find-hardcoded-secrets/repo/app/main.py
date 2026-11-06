from app.db import connect
from app.routes import register


def create_app():
    return register(connect())
