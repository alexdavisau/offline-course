sales = [12, 30, 8, 15]
total = 0
for s in sales:
    total = total + s
tmpl = "Total: {}"
print(tmpl.format(total))
average = total / len(sales)
