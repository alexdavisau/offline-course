+++
key = "counted-twice-no-sql"
work_area = "answer"

[check]
type = "answer"
expected = "45"
match = "number"
hint = "each customer in the second table has two rows among the 63. Count each of them once."
+++
# Clue 3: Counted twice

## Concept

**Question:** how many rows does the board pack's feed have, and how many different customers are in it?

Every table has a **grain**: what one row stands for. One row per customer, one row per address, one row per order.

When you join two tables, each match makes its own row. If a customer has two matching rows on the other side, that customer comes out twice, and the result's grain is no longer "one row per customer". Counting rows then overcounts customers.

## Example

A made-up vet clinic joins `pets` to `vaccinations`. The joined table has **5 rows**. Pets that appear more than once:

| pet | rows_in_join |
|---|---|
| Biscuit | 2 |
| Mango | 2 |

Biscuit and Mango each have one extra row, so 2 of the 5 rows are repeats. The join covers 5 − 2 = **3** different pets.

## Try it

The feed behind the slide, `board_pack_customers`, joins customers to `addresses`. Counting its rows gives **63**, the slide's number.

These customers appear in the feed more than once:

| customer_id | name | rows_in_feed |
|---|---|---|
| 1002 | Dev Patel | 2 |
| 1004 | Marcus Webb | 2 |
| 1005 | Yuki Tanaka | 2 |
| 1009 | Arjun Mehta | 2 |
| 1011 | Tran Minh | 2 |
| 1012 | Oscar Bennett | 2 |
| 1015 | Ngaio Parata | 2 |
| 1018 | Kwame Asante | 2 |
| 1021 | Mei Lin Wong | 2 |
| 1024 | Declan Byrne | 2 |
| 1026 | Jonah Fielding | 2 |
| 1029 | Talia Rosen | 2 |
| 1031 | Matilda Grant | 2 |
| 1036 | Finn Gallagher | 2 |
| 1040 | Liam Duong | 2 |
| 1043 | Aroha Williams | 2 |
| 1045 | Clara Schmidt | 2 |
| 1047 | Paloma Reyes | 2 |

How many **different** customers are in the feed?

Type the number in the answer box, then press **Check**. Press **Reset** to clear your answer.

## Going further

Once you've answered, here's where the extra rows came from. The `addresses` table, counted by `address_type`:

| address_type | rows |
|---|---|
| postal | 18 |
| supply | 48 |

The billing systems analyst commented on `addresses` on 1 July 2026: "addresses now holds postal addresses too. Filter on address_type = 'supply' for one row per customer." It has no replies.

## Hint

The table lists 18 customers with 2 rows each. Of the 63 rows, how many are second copies?

## Check

The answer must be the number 45 (63 rows, less 18 second copies). 63 (rows), 18 (the doubled customers) and 81 (adding instead of subtracting) fail.
