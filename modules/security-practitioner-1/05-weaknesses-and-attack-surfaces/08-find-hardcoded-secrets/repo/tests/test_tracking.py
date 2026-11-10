from app.tracking import find_parcel


class FakeDb:
    def query(self, sql, args):
        return [("SYD", "out for delivery", "2026-11-02T08:15:00+11:00")]


def test_latest_scan():
    assert find_parcel(FakeDb(), "LF-2041")[1] == "out for delivery"
