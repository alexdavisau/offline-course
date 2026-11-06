+++
id = "request"
question = "What do you look at next?"
reveals = ["cab-form"]

[[choices]]
text = "Check the dependency map: what calls the tracking API?"
to = "depmap"

[[choices]]
text = "Book it as an emergency change, so it can still go tonight"
to = "emergency"
cost = "Half an hour, and some of Hugo's trust"
+++
Sam's request:

```
Change:  tracking API, TLS 1.0 -> 1.2
When:    Friday 6 pm
Impact:  none expected
Tested:  no
Backout: not needed
```

Larkspur's change policy is pinned to the top of the form: a normal change goes to the change advisory board, which meets on Tuesdays. Only an outage or an attack in progress makes an emergency change.
