+++
key = "what-is-a-slice"
work_area = "answer"

[check]
type = "answer"
expected = '''["']?ydn["']?'''
match = "regex"
hint = "count positions from 0, and stop just before the second number: that position isn't included."
+++
# What a slice is

## Concept

Text is a row of characters, and each character has a position, counted from 0, just like the items in a list. So `word[0]` is the first character.

A **slice** takes a run of characters: `word[2:5]` starts at position 2 and stops **just before** position 5, so it gives the characters at 2, 3 and 4. The second number minus the first is how many you get.

Leave out the first number to start at the beginning, and leave out the second to go to the end. A negative position counts from the end: `word[-1]` is the last character, and `word[-3:]` is the last three.

## Example

```python
city = "Canberra"
print(city[0])
print(city[0:3])
print(city[3:])
print(city[-3:])
```

Output:

```
C
Can
berra
rra
```

## Try it

Predict the result.

```python
word = "Sydney"
print(word[1:4])
```

What does it print? Type exactly what appears in the answer box, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be `ydn`, the characters at positions 1, 2 and 3 (quotes round it are allowed, and capitals matter). `Syd` is the slip of counting from 1; `ydne` includes position 4, where the slice stops.
