+++
key = "hybrid-encryption"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Your answer"
question = """Sam says the tracking page loads slowly "because every byte of it is encrypted with the server's RSA private key".

When Lucia loads the tracking page over HTTPS, what really encrypts the page itself?"""
hint = "which kind of encryption is fast enough for a whole page, and where would its key come from?"

[[check.items.options]]
text = "a symmetric session key, agreed for this connection"
correct = true
why = "In modern TLS, the handshake agrees a session key by Diffie–Hellman, and fast symmetric encryption, such as AES, protects every byte of the page with it."

[[check.items.options]]
text = "the server's RSA private key, as Sam says"
why = "In modern TLS, the private key only proves the server is genuine during the handshake. RSA is far too slow for a whole page, and anything a private key encrypts can be read by anyone with the public key."

[[check.items.options]]
text = "Lucia's password, which only she and the server know"

[[check.items.options]]
text = "nothing: HTTPS only encrypts the login form"
+++
# Hybrid encryption in TLS

## Concept

Asymmetric encryption needs no shared secret but is slow; symmetric encryption is fast but needs a shared key. **TLS**, the S in HTTPS, uses each for what it's good at:

1. The server proves who it is with its certificate and private key (asymmetric).
2. Browser and server agree a fresh symmetric **session key**, by key exchange such as Diffie–Hellman.
3. Everything after that, the page included, is encrypted with the session key (with AES, say).

Protecting data while it crosses a network like this is **transport encryption**.

Each connection agrees its session key with a fresh, throwaway Diffie–Hellman exchange (**ephemeral** keys), so the session key is never sent, even encrypted. A server private key stolen later can't unlock recordings of earlier sessions: that's **forward secrecy**. Older TLS could instead send the secret the session key is made from, encrypted with the server's RSA key, which gives no forward secrecy.

## Example

An attacker recorded a library's HTTPS traffic for a year, then stole the web server's private key.

With forward secrecy, the recordings stay unreadable. The private key only proved the server's identity in each handshake; the session keys were agreed by throwaway Diffie–Hellman exchanges, never sent and then discarded, so the private key can't recover them.

## Try it

Read the question, pick an answer, then press **Check**. Press **Reset** to clear your pick.

## Check

One question, four options. The symmetric session key is the only right pick. Sam's claim, the server's private key, is the tempting trap (it authenticates the server; it doesn't encrypt the page). Lucia's password isn't a key for the connection, and HTTPS encrypts the whole connection, not just the login.
