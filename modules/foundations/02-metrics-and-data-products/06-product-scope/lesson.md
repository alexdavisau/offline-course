+++
key = "product-scope"
work_area = "answer"

[check]
type = "answer"
expected = "3"
match = "number"
hint = "which tables does the question actually touch? Leave out anything retired or personal."
+++
# What goes in a product

## Concept

A data product should hold **only what its purpose needs**. Extra tables do harm:

- a **retired copy** of a table, no longer updated, gives wrong answers to anyone who picks it by mistake;
- **personal details**, such as email lists, widen who can see private data, for no gain.

So decide the purpose first, then include each table only if the purpose needs it. (In Alation, the tables a data product includes are its *record sets*.)

## Example

A gym product's purpose: "**which classes are fullest?**" There are four candidate tables.

![Inside the product: bookings and classes; left out: members_email_list (personal) and bookings_2019_backup (retired).](assets/product-scope.png)

| Candidate | In the product? |
|---|---|
| `bookings`: who booked which class | yes: it counts the places taken |
| `classes`: each class and its size | yes: it says how many places there are |
| `members_email_list` | no: personal details the question doesn't need |
| `bookings_2019_backup` | no: a retired copy |

Two of the four belong.

## Try it

The café's product has one purpose: "**Which coffees sold the most this month?** Show each coffee's name."

The candidates:

- `orders`: one row per order, with the date it was placed;
- `order_items`: one row per order line, with the line's `item_id` and quantity;
- `items`: the menu, with each item's `item_id`, name and category;
- `customers`: one row per customer, with suburb and email;
- `customer_email_list`: names and emails, for marketing;
- `orders_2019_backup`: an old copy of `orders`, no longer updated.

How many of the candidates belong in the product?

Type the number (a whole number) in the answer box, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be the number 3: `orders` (for this month), `order_items` (for the quantities) and `items` (for the names, and to tell coffees apart). 6 (everything), 4 (customers too), 2 and 5 fail.
