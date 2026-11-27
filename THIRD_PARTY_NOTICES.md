# Third-party notices

Trainersaurus itself is licensed under the 0BSD licence (see `LICENSE`). It bundles the third-party items below. Each keeps its own licence, reproduced here or in the file named.

| Item | Version | Licence | Where in the repo |
|---|---|---|---|
| CodeMirror (with the simple, matchbrackets, xml, markdown, python, sql, rust, lua and toml modes) | 5.65.21 | MIT | `web/vendor/codemirror/` |
| xterm.js | 5.5.0 | MIT | `web/vendor/xterm.js`, `web/vendor/xterm.css` |
| xterm.js fit addon | 0.10.0 | MIT | `web/vendor/addon-fit.js` |
| qrcode-generator | 1.5.2 | MIT | `web/vendor/qrcode/qrcode.js` |
| SecLists, common passwords (489 entries) | commit f0ab72480bfda61feaa9131f6ef2f08a0dea78d6 | MIT | `src/accounts/common_passwords.txt` |
| Fonts: Sora, IBM Plex Sans, JetBrains Mono, Newsreader, Public Sans, Fredoka, Nunito Sans | @fontsource 5.3.0 | SIL Open Font License 1.1 | `web/vendor/fonts/` |
| CPython (Python sandbox runtime, built by script, not committed) | 3.15.0 | PSF-2.0 | `third_party/python-wasi/LICENSE-CPython.txt` |
| SQLite (same runtime) | 3.54.1 | Public domain | `third_party/python-wasi/LICENSE-SQLite.txt` |
| wasi-libc and musl (same runtime) | wasi-sdk 33 | Apache-2.0 WITH LLVM-exception, MIT, BSD, CC0 | `third_party/python-wasi/wasi-libc/` |

Copyright lines marked "(from upstream LICENSE, checked 2026-11-28)" were copied from the upstream project's LICENSE file on that date, not from text in this repository.

Rust crate dependencies (see `Cargo.lock`) have their own licences and are not listed here.

## Trademarks

CompTIA and Security+ are trademarks of CompTIA, Inc. ISC2 is a trademark of ISC2, Inc. QR Code is a registered trademark of DENSO WAVE INCORPORATED. Trainersaurus is not affiliated with or endorsed by any of them.

## CodeMirror 5.65.21

MIT licence. The minified files carry no notice of their own.

```
Copyright (C) 2017 by Marijn Haverbeke <marijn@haverbeke.berlin> and others (from upstream LICENSE, checked 2026-11-28)


Permission is hereby granted, free of charge, to any person obtaining a copy of this software and associated documentation files (the "Software"), to deal in the Software without restriction, including without limitation the rights to use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of the Software, and to permit persons to whom the Software is furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.
```

## xterm.js 5.5.0 and addon-fit 0.10.0

MIT licence. `web/vendor/xterm.css` keeps its own header. The addon is part of the same upstream project.

```
Copyright (c) 2017-2019, The xterm.js authors (https://github.com/xtermjs/xterm.js) (from upstream LICENSE, checked 2026-11-28)
Copyright (c) 2014-2016, SourceLair Private Company (https://www.sourcelair.com) (from upstream LICENSE, checked 2026-11-28)
Copyright (c) 2012-2013, Christopher Jeffrey (https://github.com/chjj/)


Permission is hereby granted, free of charge, to any person obtaining a copy of this software and associated documentation files (the "Software"), to deal in the Software without restriction, including without limitation the rights to use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of the Software, and to permit persons to whom the Software is furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.
```

## qrcode-generator 1.5.2

MIT licence. The notice is also kept in the file header. The word 'QR Code' is a registered trademark of DENSO WAVE INCORPORATED.

```
Copyright (c) 2009 Kazuhiko Arase


Permission is hereby granted, free of charge, to any person obtaining a copy of this software and associated documentation files (the "Software"), to deal in the Software without restriction, including without limitation the rights to use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of the Software, and to permit persons to whom the Software is furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.
```

## SecLists (common passwords list)

MIT licence. Source: Passwords/Common-Credentials/10-million-password-list-top-100000.txt, filtered to 12 or more characters (see `src/accounts/VERSIONS.txt`).

```
Copyright (c) 2018 Daniel Miessler (from upstream LICENSE, checked 2026-11-28)


Permission is hereby granted, free of charge, to any person obtaining a copy of this software and associated documentation files (the "Software"), to deal in the Software without restriction, including without limitation the rights to use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of the Software, and to permit persons to whom the Software is furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.
```

## Fonts

Each font family is licensed under the SIL Open Font License 1.1. The full text and copyright line for each is in the file beside the fonts:

- `web/vendor/fonts/LICENSE-sora.txt`
- `web/vendor/fonts/LICENSE-ibm-plex-sans.txt`
- `web/vendor/fonts/LICENSE-jetbrains-mono.txt`
- `web/vendor/fonts/LICENSE-newsreader.txt`
- `web/vendor/fonts/LICENSE-public-sans.txt`
- `web/vendor/fonts/LICENSE-fredoka.txt`
- `web/vendor/fonts/LICENSE-nunito-sans.txt`

## Python sandbox runtime

The runtime is built by `scripts/build-python-wasi.sh` and is not committed, but its licence texts are:

- CPython, PSF-2.0: `third_party/python-wasi/LICENSE-CPython.txt`
- SQLite, public domain: `third_party/python-wasi/LICENSE-SQLite.txt`
- wasi-libc and musl: `third_party/python-wasi/wasi-libc/` (`LICENSE`, `LICENSE-APACHE`, `LICENSE-APACHE-LLVM`, `LICENSE-MIT`, `LICENSE-cloudlibc`, `COPYRIGHT-musl`, `COPYING-musl-fts`)
