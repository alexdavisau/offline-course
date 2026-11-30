import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import checkkit  # noqa: E402

path = os.path.join(os.environ["WORK_DIR"], "main.py")


def row(name, item, cents):
    return {"name": name, "item": item, "cents": cents}


LISTS = [
    [row("Mia", "Latte", 550), row("Sam", "Scone", 450), row("Ava", "Chai", 520)],
    [row("Eli", "Muffin", 500)],
    [row("Gus", "Tea", 400), row("Fay", "Toast", 650), row("Gus", "Juice", 499), row("Ivy", "Wrap", 1200)],
    [],
]

fails = []
if not checkkit.has_node(path, "For"):
    fails = ["loop over orders with for, printing one line per order"]
else:
    for orders in LISTS:
        label = f"with {len(orders)} order{'' if len(orders) == 1 else 's'} ({', '.join(o['item'] for o in orders) or 'none'})"
        want = [f"{o['item']} for {o['name']}" for o in orders] + [f"Dear orders: {sum(1 for o in orders if o['cents'] >= 500)}"]
        msg = checkkit.expect_output(checkkit.run_with(path, {"orders": orders}, label), want, label)
        if msg:
            fails = [msg]
            break
checkkit.report(fails)
