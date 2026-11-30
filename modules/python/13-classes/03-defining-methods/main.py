class Tab:
    def __init__(self, name):
        self.name = name
        self.lines = []

    # Add the methods add, total and dearest here.


tab = Tab("Kai")
tab.add("Flat white", 520)
tab.add("Banana bread", 650)
tab.add("Water", 0)
print(tab.name, tab.total(), tab.dearest())
