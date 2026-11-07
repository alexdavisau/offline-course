+++
key = "tunnels"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Item 1"
question = """The drivers' laptops connect to Larkspur with the remote-access VPN, set up by Sam last year to keep the VPN's load down.

On Tuesday a driver's laptop downloaded a file from a site that Larkspur's web filter has blocked for months. The filter, which sits at head office, has no record of the download at all, blocked or allowed.

Why did the filter never see it?"""
hint = "the filter is at head office. Which of the laptop's traffic actually goes there?"

[[check.items.options]]
text = "the VPN encrypted it, so the filter couldn't read the request"
why = "Traffic in the tunnel is decrypted at head office, before the filter. And the filter has no record at all, not an unreadable one."

[[check.items.options]]
text = "a TLS VPN uses port 443, which the filter lets through unchecked"
why = "Whatever the VPN's port, traffic that reaches head office meets the filter there."

[[check.items.options]]
text = "a split tunnel: only Larkspur's traffic goes via head office"
correct = true
why = "Only Larkspur's own traffic goes through the tunnel. The download went straight to the internet, so it never passed the filter."

[[check.items.options]]
text = "IPsec's transport mode leaves the addresses unencrypted"
why = "Leaving addresses readable would make the request easier to filter, not harder. The request never reached the filter at all."

[[check.items]]
label = "Item 2"
question = """The Ballarat depot needs a permanent link to head office, so its PCs reach the file server in Sydney as if they were in the same building. The PCs mustn't need to do anything themselves.

Hollin's auditor adds that on the way between the depots, nobody should be able to read even which inside addresses are talking to each other.

Which should Sam set up?"""
hint = "two things to satisfy: who builds the link, and what is hidden. Check each option against both."

[[check.items.options]]
text = "a TLS VPN on each depot PC, connecting when its user signs in"
why = "That's remote access, one PC at a time: the PCs would have to do it themselves."

[[check.items.options]]
text = "a split tunnel on the depot router, for file server traffic only"
why = "Split or full is about which traffic goes through a tunnel. It doesn't say what kind of tunnel, or what it hides."

[[check.items.options]]
text = "IPsec in transport mode, between the two depots' routers"
why = "Transport mode encrypts only the payload and keeps the original addresses readable, and it's meant for two hosts talking directly."

[[check.items.options]]
text = "an IPsec tunnel in tunnel mode, between the two depots' routers"
correct = true
why = "A site-to-site tunnel between the routers needs nothing from the PCs, and tunnel mode encrypts each whole packet, inside addresses included."
+++
# Tunnels

## Concept

Security basics showed remote-access and site-to-site VPNs. Here: what carries them, and how much goes through.

**Tunnelling** wraps one network's packets inside another protocol, so they can cross a network that couldn't carry them safely.

- **IPsec** protects traffic at the network layer, usually between two gateways (site to site). In **tunnel mode** it encrypts each whole packet, addresses included, inside a new one. **Transport mode** encrypts only the contents, for two hosts talking directly.
- A **TLS VPN** uses the protocol behind HTTPS, on the same port, so it gets through most hotel and café networks: common for remote access.

A **full tunnel** sends all of a device's traffic through the organisation, and through its filtering. A **split tunnel** sends only the organisation's own traffic through; the rest goes straight to the internet. That's faster and lighter, but the organisation can't filter or log it.

## Example

A vet clinic's vets visit farms, where the guest Wi-Fi blocks every port except web ones. The clinic's IPsec VPN wouldn't connect from there, so it adds a **TLS VPN** for remote access: it runs on the web port and gets through.

The choice was about getting out of a restrictive network, not about strength: both encrypt.

## Try it

Read both questions, pick an answer for each, then press **Check**. Press **Reset** to clear your picks.

## Check

Two questions, four options each.

| Item | Asks about |
|---|---|
| 1 | What a split tunnel costs in filtering and logs |
| 2 | Choosing a VPN type and IPsec mode for a link between sites |

Item 1: the split tunnel is the only right pick: the download went straight to the internet, never through head office's filter. Encryption is the tempting trap (tunnel traffic is decrypted at head office, before the filter, and the filter has no record at all); a TLS VPN's port and IPsec's transport mode don't explain a request that never arrived. Item 2: an IPsec tunnel in tunnel mode between the routers is the only right pick: site to site, so the PCs do nothing, and the whole packet is encrypted. Transport mode is the tempting trap (it leaves the inside addresses readable); a TLS VPN on each PC is remote access; split tunnelling doesn't choose the tunnel.
