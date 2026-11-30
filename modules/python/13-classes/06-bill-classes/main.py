# Project: a bill made of classes. The lesson has the brief.

# 1. The Order dataclass.


# 2. The Bill class.


bill = Bill(10)
bill.add(Order("Ava", "Pizza", 1850, 2))
bill.add(Order("Mia", "Pasta", 1600))
bill.add(Order("Leo", "Salad", 1150))
bill.add(Order("Leo", "Juice", 200))
print(bill)
print(bill.owes())
