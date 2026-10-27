// The tester only ever drives a scratch server: refuse the live addresses
// before any request is made (design A1).
const LIVE_PORTS = new Set(["8747", "4747"]);
const LIVE_HOSTS = new Set(["trainer.herpaderpa.cc", "192.168.1.22"]);

export function assertScratchTarget(url) {
  const refuse = (why) => { throw new Error(`refusing ${url}: ${why}`); };
  let u;
  try { u = new URL(url); } catch { return refuse("not a valid URL"); }
  const host = u.hostname.toLowerCase().replace(/\.+$/, ""); // `x.cc.` is `x.cc`
  if (LIVE_HOSTS.has(host)) refuse(`${host} is a live address`);
  // An omitted port is the scheme's default, never a live port.
  if (LIVE_PORTS.has(u.port)) refuse(`port ${u.port} is a live port`);
}
