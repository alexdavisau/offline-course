def share(to_pay, friends=4):
    return to_pay // (friends * 100)


print(share(5445))
print(share(5445, 3))
