+++
key = "non-capturing"
work_area = "editor"
editable = ["pattern.txt"]

[check]
type = "python"
script = "../../_lib/regexcheck.py"
timeout_secs = 15
+++
# Groups that don't capture: (?:…)

## Concept

Sometimes a group is there only to hold a pattern together, for a `|` or a repeat, and you don't want its text. `(?:…)` is a **non-capturing group**: it groups exactly as `( )` does, but captures nothing, gets no number and doesn't count as a group for findall.

That matters because findall's result depends on how many groups capture. Two capturing groups give a pair for each match, even if you wanted only one of them; Python writes a pair as a tuple, `('a', '1')`, and the check writes it as a list, `["a", "1"]`. Make the other group non-capturing and findall gives single texts again.

## Example

A bakery's order lines, where only the number of each roll or loaf is wanted:

```
(roll|loaf)s? x([0-9]+)
(?:roll|loaf)s? x([0-9]+)
```

On `rolls x6, loaf x2`, the first pattern gives `[["roll", "6"], ["loaf", "2"]]`, and the second gives `["6", "2"]`.

## Try it

Larkspur's file server logs each request as a method, a path and a status. Tom wants the file names from the `GET` and `POST` requests under `/files/`:

- `GET /files/rates-2026.pdf 200` gives `["rates-2026.pdf"]`
- `POST /files/manifest.csv 201` gives `["manifest.csv"]`
- `GET /files/depot_readings.csv 200` gives `["depot_readings.csv"]`
- No match on `DELETE /files/old-rates.pdf 204` or `GET /status 200`

Write your pattern in `pattern.txt`, then press **Check**. Press **Reset** to go back to the starting file.

## Hint

The method needs a group for its `|`, but its text isn't wanted. The file name runs up to the next space.

## Check

Mode `findall`: each line's list must be exactly the file name. Hidden: `POST /files/Pallet-Labels.PDF 201`, `GET /files/archive.tar.gz 304`; no match on `HEAD /files/rates-2026.pdf 200`, `PUT /files/manifest.csv 201`, `GET /files/ 404` or `GET /admin/config.php 200`. `(?:GET|POST) /files/(\S+)` passes, and so does `[^ ]+` for the name.
