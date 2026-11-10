import logging
import secrets

log = logging.getLogger("tracking")


def handle(error):
    ref = secrets.token_hex(4)
    log.error("ref %s: %r", ref, error)
    return f"Sorry, something went wrong (ref {ref}).", 500
