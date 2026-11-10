from app.booking import book_slot
from app.tracking import find_parcel


def register(db):
    return {
        "/track": lambda ref: find_parcel(db, ref),
        "/book": lambda slot, who: book_slot(db, slot, who),
    }
