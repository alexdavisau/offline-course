+++
key = "key-storage"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Your answer"
question = "Larkspur is setting up an internal certificate authority. Its private key must never leave tamper-resistant hardware that Larkspur controls, and must still be usable if the CA server itself dies. Where should the key live?"
hint = "it must survive the CA server failing. Which home isn't tied to one machine?"

[[check.items.options]]
text = "the TPM chip in the CA server"
why = "A TPM's keys are tied to that one machine. If the server dies, the CA's key dies with it."

[[check.items.options]]
text = "a hardware security module (HSM)"
correct = true
why = "An HSM is tamper-resistant hardware built for high-value keys. The key is used inside it and never leaves, and a second unit can hold a protected backup."

[[check.items.options]]
text = "an encrypted file in Tom's password manager"

[[check.items.options]]
text = "the secure enclave on Margaret's phone"
+++
# Where keys live

## Concept

A key is only as safe as where it's kept. In hardware, the key is used inside the chip and never leaves it.

- **TPM** (Trusted Platform Module): a chip in one computer, holding that device's keys, such as its disk encryption key. Its keys are tied to that device.
- **HSM** (hardware security module): dedicated, tamper-resistant hardware for high-value keys, such as a certificate authority's. Units can be paired so a backup survives one failing.
- **Secure enclave**: a protected part of a device's processor, for that device's keys.
- **KMS** (key management system): a service, often in the cloud, that creates, stores, rotates and logs the use of keys for many systems.
- **Key escrow**: a trusted party keeps a copy of a key, so data can be recovered if the key is lost.

The exam objectives also list key "tools" without naming any.

## Example

A school's laptops use full-disk encryption. Each laptop's disk key sits in its own **TPM**, which releases it only when that laptop starts up unchanged.

Pull the drive out and put it in another computer, and there's no key: it never left the first laptop's chip.

## Try it

Read the question, pick an answer, then press **Check**. Press **Reset** to clear your pick.

## Check

One question, four options. The HSM is the only right pick: tamper-resistant, built for a CA's key, and backed up to a second unit. The TPM is the tempting trap (tamper-resistant, but tied to one server). A password manager isn't hardware, and a secure enclave on someone's phone is tied to that phone.
