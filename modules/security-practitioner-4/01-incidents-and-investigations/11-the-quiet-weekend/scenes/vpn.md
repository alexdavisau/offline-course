+++
id = "vpn"
question = "You know how they got in. What next?"
reveals = ["vpn-advisory", "unpatched"]

[[choices]]
text = "Call Margaret, legal counsel and the cyber insurer before anything else"
to = "legal"

[[choices]]
text = "Restore the servers from backup now; the VPN firmware can wait for Tuesday's change board"
to = "restore-blind"
+++
Tom reads `vpn-bne`'s status page, then its log:

```
firmware  9.1 (9.4 available)
02:14:07  sign-in  admin
          from 203.0.113.230
          password step: none
02:16:40  session to 10.20.40.10
```

A September advisory warned that firmware before 9.4 lets anyone sign in without a password. `vpn-bne` was never updated. The session at 02:16 went to `sync-bne`.
