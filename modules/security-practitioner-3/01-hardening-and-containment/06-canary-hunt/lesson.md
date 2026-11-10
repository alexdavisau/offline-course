+++
key = "canary-hunt"
work_area = "terminal"
editable = ["auth.log", "api.log"]

[check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\""]
timeout_secs = 10
+++
# Hunt the canaries

## Concept

Bait only helps if someone looks for it. Each kind leaves its trace in a different log, so a hunt reads them all:

- a canary account shows up in the **sign-in log**, as a sign-in, failed or not;
- a honeytoken key shows up in the **API log**, as a request.

`cat` joins files into one stream, so a single `grep -E` with `|` searches both logs for both baits at once.

Bait is chosen to look real, so it sits close to real things. Match it **exactly**: the whole account name, not the start of a real account's, and the whole key, not the start that other keys share.

The address that tripped the bait is the lead. `awk '{print $NF}'` takes the last field, and `sort -u` lists each address once, however often it came back.

## Example

A school planted a fake staff account, `relief-admin`, and a fake key, `tk_9QxTb2Lm`, in an old script. One `grep` reads both of its logs:

```
$ cat signin.log web.log |
>  grep -E 'relief-admin |tk_9QxTb2Lm' |
>  awk '{print $NF}' | sort -u
192.0.2.19
198.51.100.7
```

The space after `relief-admin` stops `relief-admin2`, a real account, matching. Your prompt and paths will look different.

## Try it

Larkspur planted two baits on the booking servers:

- a canary account, `svc-reports-old`, that nobody uses;
- a honeytoken API key, `lsk_test_EUHwhk9mT7xOGp6NBzH8nGVH`, left in an old settings file.

`auth.log` and `api.log` are last night's logs from one server.

1. Save your pattern, for `grep -E`, on one line in `pattern.txt`, to find every line where either bait was used. The check tries it on another night's logs too.
2. Save the addresses those lines came from, one per line and each once, in `canary-hits.txt`.

Press **Check** when both files are saved. Press **Reset** to start again.

## Hint

Two decoys sit close to the baits: a real account whose name starts the same way, and another test key whose first characters match. Give `grep` both logs, and check each address appears once.

## Check

Two things are checked. `pattern.txt` must hold one line, a pattern for `grep -E`. The check tries it on probe lines (the canary account and key from addresses in neither log) and on another night's logs the learner never sees (`check-data/auth.log` and `check-data/api.log`, other addresses), so a list of tonight's addresses fails. It must match a sign-in to `svc-reports-old` and a request with the canary key, and must not match the real `svc-reports` account (signing in, ok or failed), the QA team's test key `lsk_test_EUHwhk8OZyJI39ckpJTcAdAP` (a pattern with only the key's start matches it), a key that differs from the canary only in its last two characters (so any part of the key alone fails), another account ending `-old` (`svc-scan-old`) or a partner's live key. Quotes, `\d`, `\w` or `\s`, an empty match and an unreadable pattern fail with their own messages.

`canary-hits.txt` must list the three addresses, `198.51.100.217` (in both logs), `203.0.113.166` (auth.log only) and `198.51.100.98` (api.log only), in any order, each once. An address of the real `svc-reports` account (`10.20.4.21`, `192.0.2.40`) or of the QA key (`10.20.7.33`, `203.0.113.249`), whole lines, a repeated address, a missing log's address and an address in neither log each fail with their own message.

It draws on: the Shell course's `cat`, pipes, `awk` fields and `sort -u`, and the Regex course's alternation.
