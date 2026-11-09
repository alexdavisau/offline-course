+++
id = "memory"
question = "What next?"
reveals = ["memory-first"]

[[choices]]
text = "Check that last night's backups are safe"
to = "backups"

[[choices]]
text = "Ask Tom how an attacker could have reached the depot's servers"
to = "tom"
+++
Sam dumps `sync-bne`'s memory to his workstation, records its SHA-256 in the custody log, and reads the process list from it.

```
02:40  encryptor started by a
       remote session from
       10.20.40.1
```

"That's not a person's PC," Sam says. "`10.20.40.1` is `vpn-bne`, the depot's VPN appliance. It links the depot to head office and lets the drivers' phones in."
