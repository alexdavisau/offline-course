class Tab:
    def __init__(self, name):
        self.name = name
        self.lines = []

    # Add the methods add, total and dearest here.
    def add(self, item, cents):
        self.lines.append((item, cents))

    def total(self):
        cents_so_far = 0
        for item, cents in self.lines:
            cents_so_far = cents_so_far + cents
        return cents_so_far

    def dearest(self):
        best = None
        best_cents = -1
        for item, cents in self.lines:
            if cents > best_cents:
                best = item
                best_cents = cents
        return best


tab = Tab("Kai")
tab.add("Flat white", 520)
tab.add("Banana bread", 650)
tab.add("Water", 0)
print(tab.name, tab.total(), tab.dearest())
