def find_parcel(db, ref):
    """The latest scan of parcel ref, or None."""
    rows = db.query("SELECT depot, status, scanned_at FROM scans "
                    "WHERE ref = ? ORDER BY scanned_at DESC LIMIT 1", (ref,))
    return rows[0] if rows else None
