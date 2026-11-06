from app.booking import book_slot


class FakeDb:
    def __init__(self):
        self.free = True

    def execute(self, sql, args):
        if self.free:
            self.free = False
            return 1
        return 0


def test_second_booking_fails():
    db = FakeDb()
    assert book_slot(db, 7, "a") and not book_slot(db, 7, "b")
