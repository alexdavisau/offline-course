# report.py: totals for the week
# written in a hurry, tidy later
sales = [12, 30, 8, 15]
tmp = 0
for s in sales:
    # add each sale
    tmp = tmp + s
tmpl = "Total: {}"
# show it
print(tmpl.format(tmp))
average = tmp / len(sales)
