def book_slot(db, slot, customer):
    """Hold the slot and book it in one step, so two customers can't both get it."""
    held = db.execute("UPDATE slots SET customer = ? "
                      "WHERE id = ? AND customer IS NULL", (customer, slot))
    return held == 1
