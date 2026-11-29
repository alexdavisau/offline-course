// The tester only ever drives a scratch server: refuse the live addresses
// before any request is made (design A1). Anything off this machine's
// loopback is refused too, unless `allowRemote` (--allow-remote-target, for
// a scratch container on a private network); the live list never passes.
const LIVE_PORTS = new Set(["8747", "4747"]);
// The live hosts to refuse come from TESTER_LIVE_HOSTS (comma-separated host
// names or IPv4 addresses), read at each call. Fail closed: with
// `allowRemote` and no list, every non-loopback target would pass, so that
// combination is refused.
const liveHosts = () => new Set((process.env.TESTER_LIVE_HOSTS || "").split(",").map((h) => h.trim().toLowerCase()).filter(Boolean));

// An IPv6 address with an IPv4 inside, as the URL parser writes it
// (`::ffff:hhhh:hhhh` mapped, `::ffff:0:hhhh:hhhh` translated, `::hhhh:hhhh`
// the old compatible form): that IPv4 as dotted text, else null.
function embeddedIPv4(host) {
  const m = /^\[::(?:ffff:(?:0:)?)?([0-9a-f]{1,4}):([0-9a-f]{1,4})\]$/.exec(host);
  if (!m) return null;
  const [a, b] = [parseInt(m[1], 16), parseInt(m[2], 16)];
  return `${a >> 8}.${a & 255}.${b >> 8}.${b & 255}`;
}

const isLoopbackV4 = (h) => /^127\.\d{1,3}\.\d{1,3}\.\d{1,3}$/.test(h);

/** Whether `host` (a URL's hostname, lower case, no trailing dot) is this machine's loopback. */
export function isLoopback(host) {
  if (host === "localhost" || host === "[::1]" || isLoopbackV4(host)) return true;
  const v4 = embeddedIPv4(host);
  return !!v4 && isLoopbackV4(v4);
}

export function assertScratchTarget(url, { allowRemote = false } = {}) {
  const refuse = (why) => { throw new Error(`refusing ${url}: ${why}`); };
  let u;
  try { u = new URL(url); } catch { return refuse("not a valid URL"); }
  const host = u.hostname.toLowerCase().replace(/\.+$/, ""); // `x.cc.` is `x.cc`
  const v4 = embeddedIPv4(host);
  const live = liveHosts();
  if (allowRemote && live.size === 0) refuse("--allow-remote-target needs TESTER_LIVE_HOSTS (comma-separated live host names or IPv4 addresses to refuse); it is unset or empty");
  if (live.has(host) || (v4 && live.has(v4))) refuse(`${host} is a live address`);
  // An omitted port is the scheme's default, never a live port.
  if (LIVE_PORTS.has(u.port)) refuse(`port ${u.port} is a live port`);
  if (!allowRemote && !isLoopback(host)) refuse(`${host} is not a loopback address (--allow-remote-target allows a remote scratch server)`);
}
