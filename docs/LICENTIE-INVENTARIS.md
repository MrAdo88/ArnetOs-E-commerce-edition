# Licentie-inventaris ARNET Desktop

Gemaakt met `python3 tools/licentie-inventaris.py` (AUIC fase 9, B142). Telt alle onderdelen van derden
die in de app terechtkomen: Rust (app en runtime, alle doelsystemen, zonder testonderdelen) en npm
(zonder ontwikkelonderdelen). Eigen ARNET-code is niet meegeteld. Overgenomen code uit OpenJarvis staat
in `THIRD_PARTY_NOTICES.md`.

- Totaal: **622** onderdelen (588 Rust, 34 npm)
- Toegestaan (permissief, alleen vermelding nodig): **615**
- Mag met voorwaarden (bijv. MPL-2.0: wijzigingen in die bestanden delen): **5**
- Handmatig controleren (onbekend of sterk copyleft): **2**

## Vragen aandacht

| Soort | Onderdeel | Licentie | Oordeel |
|---|---|---|---|
| Rust | cssparser v0.37.0 | MPL-2.0 | voorwaarden |
| Rust | cssparser-macros v0.7.1 | MPL-2.0 | voorwaarden |
| Rust | dtoa-short v0.3.5 | MPL-2.0 | voorwaarden |
| Rust | option-ext v0.2.0 | MPL-2.0 | voorwaarden |
| Rust | selectors v0.38.0 | MPL-2.0 | voorwaarden |
| npm | @fontsource-variable/inter v5.3.0 | OFL-1.1 | controleren |
| npm | @fontsource-variable/jetbrains-mono v5.3.0 | OFL-1.1 | controleren |

MPL-2.0 (Mozilla Public License) mag in een gesloten, commerciële app: de voorwaarden gelden per bestand.
ARNET wijzigt deze onderdelen niet; hun broncode is openbaar (crates.io). Bij een wijziging moeten die
gewijzigde bestanden onder MPL-2.0 gedeeld worden.

## Buiten Rust en npm

| Onderdeel | Hoe | Licentie | Opmerking |
|---|---|---|---|
| whisper.cpp v1.9.5 (spraak naar tekst) | Meegeleverd in de installer (`tools/whisper-desktop.sh`) | MIT | Licentietekst gaat mee als `LICENSE-whisper.cpp.txt` |
| Whisper-modellen (bijv. base) | Door de gebruiker gedownload na een klik | MIT (OpenAI) | Niet meegeleverd |
| Piper (tekst naar spraak) | Door de gebruiker gedownload na een klik (`spraak.rs`) | MIT | Niet meegeleverd |
| Piper-stemmen | Door de gebruiker gedownload | Per stem verschillend (zie de modelkaart van de stem) | Niet meegeleverd; de gebruiker kiest |
| Sherpa-ONNX v2.0.3 (spraakmotor) | Door de gebruiker gedownload na een klik (`spraak_sherpa.rs`) | Apache-2.0 | Niet meegeleverd; SHA-256 gecontroleerd |
| Kroko-ASR NL Community-model (Banafo), meeschrijven, B375 | Door de gebruiker gedownload na een klik (`spraak_kroko.rs`), uitgepakt in de modelmap met `LICENTIE.txt` | CC-BY-SA (Banafo; de modelkaart noemt geen versienummer); naamsvermelding in Voice Studio | Niet meegeleverd; SHA-256 gecontroleerd, vaste versie |
| arnet-vad (eigen hulpprogramma, B377) | Meegeleverd in de Desktop-app (naast whisper), gebouwd uit `tools/arnet-parakeet/` | Eigen code; `c-api.h` Apache-2.0 (zie arnet-parakeet) | Laadt de door de gebruiker gedownloade Sherpa-ONNX-bibliotheek en spraakdetectie (Silero VAD, MIT) |
| arnet-kroko (eigen hulpprogramma, B375) | Meegeleverd in de Desktop-app (naast whisper), gebouwd uit `tools/arnet-parakeet/` | Eigen code; `c-api.h` Apache-2.0 (zie arnet-parakeet) | Laadt de door de gebruiker gedownloade Sherpa-ONNX-bibliotheek |
| arnet-parakeet (eigen hulpprogramma, B373) met `c-api.h` van Sherpa-ONNX v2.0.3 | Meegeleverd in de Desktop-app (naast whisper), gebouwd uit `tools/arnet-parakeet/` | Eigen code; `c-api.h` Apache-2.0 (Xiaomi/k2-fsa), licentietekst meegeleverd als `LICENSE-sherpa-onnx-c-api.txt` | Laadt de door de gebruiker gedownloade Sherpa-ONNX-bibliotheek |
| NVIDIA Parakeet TDT 0.6B v3 (spraak naar tekst) | Door de gebruiker gedownload na een klik (`spraak_sherpa.rs`) | CC-BY-4.0 (NVIDIA) | Niet meegeleverd; SHA-256 gecontroleerd |
| Silero VAD (`silero_vad.onnx`, spraakdetectie, B366) | Door de gebruiker gedownload na een klik of samen met Parakeet (`spraak_sherpa.rs`) | MIT (Silero Team) | Niet meegeleverd; SHA-256 gecontroleerd |
| Tokenbestand Parakeet TDT v3 (`tokenizer.json`, eigen woorden, B371) | Door de gebruiker gedownload na een klik of samen met Parakeet (`spraak_sherpa.rs`) | CC-BY-4.0 (NVIDIA) | Niet meegeleverd; SHA-256 gecontroleerd, vaste versie |
| Supertone Supertonic 3 (tekst naar spraak) | Door de gebruiker gedownload na een klik (`spraak_sherpa.rs`) | OpenRAIL-M (model) / MIT (SDK) | Niet meegeleverd; SHA-256 gecontroleerd |
| Ollama en modellen (Llama, Qwen, Mistral, …) | Door de gebruiker zelf geïnstalleerd of gedownload | Ollama: MIT; modellen: eigen licenties (bijv. Llama Community License, Apache-2.0) | Niet meegeleverd; ARNET verspreidt geen modellen |
| OpenJarvis-code | Overgenomen in de ARNET-kern | Apache-2.0 | Zie `THIRD_PARTY_NOTICES.md` en `licenses/OpenJarvis-LICENSE.txt` |

## Licenties (aantal onderdelen)

| Licentie | Aantal |
|---|---|
| MIT OR Apache-2.0 | 291 |
| MIT | 155 |
| Apache-2.0 OR MIT | 44 |
| MIT/Apache-2.0 | 24 |
| Zlib OR Apache-2.0 OR MIT | 19 |
| Unicode-3.0 | 18 |
| BSD-3-Clause | 6 |
| Apache-2.0 | 5 |
| Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | 5 |
| Apache-2.0/MIT | 5 |
| ISC | 5 |
| MPL-2.0 | 5 |
| Unlicense OR MIT | 4 |
| Apache-2.0 OR ISC OR MIT | 3 |
| CDLA-Permissive-2.0 | 3 |
| MIT OR Apache-2.0 OR Zlib | 3 |
| (MIT OR Apache-2.0) AND Unicode-3.0 | 2 |
| BSD-2-Clause OR Apache-2.0 OR MIT | 2 |
| BSD-3-Clause OR MIT OR Apache-2.0 | 2 |
| MIT OR Apache-2.0 OR LGPL-2.1-or-later | 2 |
| MIT OR Zlib OR Apache-2.0 | 2 |
| OFL-1.1 | 2 |
| Unlicense/MIT | 2 |
| Zlib | 2 |
| (Apache-2.0 OR MIT) AND BSD-3-Clause | 1 |
| 0BSD | 1 |
| 0BSD OR MIT OR Apache-2.0 | 1 |
| Apache-2.0 / MIT | 1 |
| Apache-2.0 AND ISC | 1 |
| Apache-2.0 AND MIT | 1 |
| Apache-2.0 WITH LLVM-exception | 1 |
| BSD-3-Clause AND MIT | 1 |
| BSD-3-Clause/MIT | 1 |
| CC0-1.0 OR MIT-0 OR Apache-2.0 | 1 |
| MIT / Apache-2.0 | 1 |

## Alle onderdelen

| Soort | Onderdeel | Licentie |
|---|---|---|
| Rust | adler2 v2.0.1 | 0BSD OR MIT OR Apache-2.0 |
| Rust | adobe-cmap-parser v0.4.1 | MIT |
| Rust | aead v0.5.2 | MIT OR Apache-2.0 |
| Rust | aes v0.8.4 | MIT OR Apache-2.0 |
| Rust | aho-corasick v1.1.5 | Unlicense OR MIT |
| Rust | aliasable v0.1.3 | MIT |
| Rust | alloc-no-stdlib v3.0.0 | BSD-3-Clause |
| Rust | alloc-stdlib v0.3.0 | BSD-3-Clause |
| Rust | android_system_properties v0.1.6 | MIT OR Apache-2.0 |
| Rust | anyhow v1.0.104 | MIT OR Apache-2.0 |
| Rust | argon2 v0.5.3 | MIT OR Apache-2.0 |
| Rust | atk v0.18.2 | MIT |
| Rust | atk-sys v0.18.2 | MIT |
| Rust | atomic-waker v1.1.2 | Apache-2.0 OR MIT |
| Rust | auto-launch v0.6.0 | MIT |
| Rust | autocfg v1.5.1 | Apache-2.0 OR MIT |
| Rust | base64 v0.21.7 | MIT OR Apache-2.0 |
| Rust | base64 v0.22.1 | MIT OR Apache-2.0 |
| Rust | base64 v0.23.1 | MIT OR Apache-2.0 |
| Rust | base64ct v1.8.3 | Apache-2.0 OR MIT |
| Rust | bit-set v0.8.0 | Apache-2.0 OR MIT |
| Rust | bit-vec v0.8.0 | Apache-2.0 OR MIT |
| Rust | bitflags v1.3.2 | MIT/Apache-2.0 |
| Rust | bitflags v2.13.2 | MIT OR Apache-2.0 |
| Rust | blake2 v0.10.6 | MIT OR Apache-2.0 |
| Rust | block-buffer v0.10.4 | MIT OR Apache-2.0 |
| Rust | block-padding v0.3.3 | MIT OR Apache-2.0 |
| Rust | block2 v0.6.2 | MIT |
| Rust | brotli v9.0.0 | BSD-3-Clause AND MIT |
| Rust | brotli-decompressor v6.0.1 | BSD-3-Clause/MIT |
| Rust | bstr v1.13.1 | MIT OR Apache-2.0 |
| Rust | bufstream v0.1.4 | MIT/Apache-2.0 |
| Rust | bumpalo v3.20.3 | MIT OR Apache-2.0 |
| Rust | bytemuck v1.25.2 | Zlib OR Apache-2.0 OR MIT |
| Rust | byteorder v1.5.0 | Unlicense OR MIT |
| Rust | bytes v1.12.1 | MIT |
| Rust | cairo-rs v0.18.5 | MIT |
| Rust | cairo-sys-rs v0.18.2 | MIT |
| Rust | camino v1.2.6 | MIT OR Apache-2.0 |
| Rust | cargo-platform v0.1.9 | MIT OR Apache-2.0 |
| Rust | cargo_metadata v0.19.2 | MIT |
| Rust | cargo_toml v1.0.1 | Apache-2.0 OR MIT |
| Rust | cbc v0.1.2 | MIT OR Apache-2.0 |
| Rust | cc v1.9.0 | MIT OR Apache-2.0 |
| Rust | cesu8 v1.1.0 | Apache-2.0/MIT |
| Rust | cfb v0.14.0 | MIT |
| Rust | cff-parser v0.2.0 | MIT OR Apache-2.0 |
| Rust | cfg-expr v0.15.8 | MIT OR Apache-2.0 |
| Rust | cfg-if v1.0.5 | MIT OR Apache-2.0 |
| Rust | cfg_aliases v0.2.2 | MIT |
| Rust | chacha20 v0.10.2 | MIT OR Apache-2.0 |
| Rust | chacha20 v0.9.1 | Apache-2.0 OR MIT |
| Rust | chacha20poly1305 v0.10.1 | Apache-2.0 OR MIT |
| Rust | chrono v0.4.45 | MIT OR Apache-2.0 |
| Rust | chrono-tz v0.10.4 | MIT OR Apache-2.0 |
| Rust | cipher v0.4.4 | MIT OR Apache-2.0 |
| Rust | combine v4.6.9 | MIT |
| Rust | cookie v0.18.3 | MIT OR Apache-2.0 |
| Rust | core-foundation v0.10.1 | MIT OR Apache-2.0 |
| Rust | core-foundation v0.9.4 | MIT OR Apache-2.0 |
| Rust | core-foundation-sys v0.8.7 | MIT OR Apache-2.0 |
| Rust | core-graphics v0.25.0 | MIT OR Apache-2.0 |
| Rust | core-graphics-types v0.2.0 | MIT OR Apache-2.0 |
| Rust | core_detect v1.0.0 | MIT/Apache-2.0 |
| Rust | cpufeatures v0.2.17 | MIT OR Apache-2.0 |
| Rust | cpufeatures v0.3.1 | MIT OR Apache-2.0 |
| Rust | crc32fast v1.5.3 | MIT OR Apache-2.0 |
| Rust | crossbeam-channel v0.5.17 | MIT OR Apache-2.0 |
| Rust | crossbeam-utils v0.8.23 | MIT OR Apache-2.0 |
| Rust | crypto-common v0.1.7 | MIT OR Apache-2.0 |
| Rust | cssparser v0.37.0 | MPL-2.0 |
| Rust | cssparser-macros v0.7.1 | MPL-2.0 |
| Rust | ctor v1.0.13 | Apache-2.0 OR MIT |
| Rust | darling v0.24.1 | MIT |
| Rust | darling_core v0.24.1 | MIT |
| Rust | darling_macro v0.24.1 | MIT |
| Rust | data-encoding v2.11.1 | MIT |
| Rust | dbus v0.9.12 | Apache-2.0/MIT |
| Rust | dbus-secret-service v4.1.0 | MIT OR Apache-2.0 |
| Rust | deranged v0.5.9 | MIT OR Apache-2.0 |
| Rust | derive_more v2.1.1 | MIT |
| Rust | derive_more-impl v2.1.1 | MIT |
| Rust | digest v0.10.7 | MIT OR Apache-2.0 |
| Rust | dirs v6.0.0 | MIT OR Apache-2.0 |
| Rust | dirs v7.0.0 | MIT OR Apache-2.0 |
| Rust | dirs-sys v0.5.0 | MIT OR Apache-2.0 |
| Rust | dispatch2 v0.3.1 | Zlib OR Apache-2.0 OR MIT |
| Rust | displaydoc v0.2.7 | MIT OR Apache-2.0 |
| Rust | dlopen2 v0.8.2 | MIT |
| Rust | dlopen2_derive v0.4.3 | MIT |
| Rust | dom_query v0.28.0 | MIT |
| Rust | dpi v0.1.2 | Apache-2.0 AND MIT |
| Rust | dtoa v1.0.11 | MIT OR Apache-2.0 |
| Rust | dtoa-short v0.3.5 | MPL-2.0 |
| Rust | dunce v1.0.5 | CC0-1.0 OR MIT-0 OR Apache-2.0 |
| Rust | dyn-clone v1.0.20 | MIT OR Apache-2.0 |
| Rust | ecb v0.1.2 | MIT |
| Rust | email-encoding v0.4.3 | MIT OR Apache-2.0 |
| Rust | email_address v0.2.9 | MIT |
| Rust | embed-resource v3.0.12 | MIT |
| Rust | embed_plist v1.2.2 | MIT OR Apache-2.0 |
| Rust | encoding_rs v0.8.42 | (Apache-2.0 OR MIT) AND BSD-3-Clause |
| Rust | enigo v0.6.1 | MIT |
| Rust | equivalent v1.0.3 | Apache-2.0 OR MIT |
| Rust | erased-serde v0.4.10 | MIT OR Apache-2.0 |
| Rust | errno v0.3.14 | MIT OR Apache-2.0 |
| Rust | euclid v0.20.14 | MIT / Apache-2.0 |
| Rust | fallible-iterator v0.3.0 | MIT/Apache-2.0 |
| Rust | fallible-streaming-iterator v0.1.9 | MIT/Apache-2.0 |
| Rust | fastrand v2.5.0 | Apache-2.0 OR MIT |
| Rust | fdeflate v0.3.7 | MIT OR Apache-2.0 |
| Rust | field-offset v0.3.6 | MIT OR Apache-2.0 |
| Rust | filetime v0.2.29 | MIT/Apache-2.0 |
| Rust | find-msvc-tools v0.1.15 | MIT OR Apache-2.0 |
| Rust | flate2 v1.1.10 | MIT OR Apache-2.0 |
| Rust | fnv v1.0.7 | Apache-2.0 / MIT |
| Rust | foldhash v0.2.0 | Zlib |
| Rust | foreign-types v0.5.0 | MIT/Apache-2.0 |
| Rust | foreign-types-macros v0.2.4 | MIT/Apache-2.0 |
| Rust | foreign-types-shared v0.3.1 | MIT/Apache-2.0 |
| Rust | form_urlencoded v1.2.3 | MIT OR Apache-2.0 |
| Rust | fs2 v0.4.3 | MIT/Apache-2.0 |
| Rust | futures-channel v0.3.34 | MIT OR Apache-2.0 |
| Rust | futures-core v0.3.34 | MIT OR Apache-2.0 |
| Rust | futures-executor v0.3.34 | MIT OR Apache-2.0 |
| Rust | futures-io v0.3.34 | MIT OR Apache-2.0 |
| Rust | futures-macro v0.3.34 | MIT OR Apache-2.0 |
| Rust | futures-sink v0.3.34 | MIT OR Apache-2.0 |
| Rust | futures-task v0.3.34 | MIT OR Apache-2.0 |
| Rust | futures-util v0.3.34 | MIT OR Apache-2.0 |
| Rust | gdk v0.18.2 | MIT |
| Rust | gdk-pixbuf v0.18.5 | MIT |
| Rust | gdk-pixbuf-sys v0.18.0 | MIT |
| Rust | gdk-sys v0.18.2 | MIT |
| Rust | gdkwayland-sys v0.18.2 | MIT |
| Rust | gdkx11 v0.18.2 | MIT |
| Rust | gdkx11-sys v0.18.2 | MIT |
| Rust | generic-array v0.14.7 | MIT |
| Rust | gethostname v1.1.0 | Apache-2.0 |
| Rust | getrandom v0.2.17 | MIT OR Apache-2.0 |
| Rust | getrandom v0.3.4 | MIT OR Apache-2.0 |
| Rust | getrandom v0.4.3 | MIT OR Apache-2.0 |
| Rust | gio v0.18.4 | MIT |
| Rust | gio-sys v0.18.1 | MIT |
| Rust | glib v0.18.5 | MIT |
| Rust | glib-macros v0.18.5 | MIT |
| Rust | glib-sys v0.18.1 | MIT |
| Rust | glob v0.3.4 | MIT OR Apache-2.0 |
| Rust | gobject-sys v0.18.0 | MIT |
| Rust | gtk v0.18.2 | MIT |
| Rust | gtk-sys v0.18.2 | MIT |
| Rust | gtk3-macros v0.18.2 | MIT |
| Rust | hashbrown v0.12.3 | MIT OR Apache-2.0 |
| Rust | hashbrown v0.16.1 | MIT OR Apache-2.0 |
| Rust | hashbrown v0.17.1 | MIT OR Apache-2.0 |
| Rust | hashify v0.2.9 | Apache-2.0 OR MIT |
| Rust | hashlink v0.12.2 | MIT OR Apache-2.0 |
| Rust | heck v0.4.1 | MIT OR Apache-2.0 |
| Rust | heck v0.5.0 | MIT OR Apache-2.0 |
| Rust | hkdf v0.12.4 | MIT OR Apache-2.0 |
| Rust | hmac v0.12.1 | MIT OR Apache-2.0 |
| Rust | hostname v0.4.2 | MIT |
| Rust | html5ever v0.39.0 | MIT OR Apache-2.0 |
| Rust | http v1.5.0 | MIT OR Apache-2.0 |
| Rust | http-body v1.1.0 | MIT |
| Rust | http-body-util v0.1.5 | MIT |
| Rust | httparse v1.10.1 | MIT OR Apache-2.0 |
| Rust | httpdate v1.0.3 | MIT OR Apache-2.0 |
| Rust | hyper v1.12.0 | MIT |
| Rust | hyper-rustls v0.27.10 | Apache-2.0 OR ISC OR MIT |
| Rust | hyper-util v0.1.21 | MIT |
| Rust | iana-time-zone v0.1.65 | MIT OR Apache-2.0 |
| Rust | iana-time-zone-haiku v0.1.2 | MIT OR Apache-2.0 |
| Rust | ico v0.5.0 | MIT |
| Rust | icu_collections v2.3.0 | Unicode-3.0 |
| Rust | icu_locale_core v2.3.0 | Unicode-3.0 |
| Rust | icu_normalizer v2.3.0 | Unicode-3.0 |
| Rust | icu_normalizer_data v2.3.0 | Unicode-3.0 |
| Rust | icu_properties v2.3.0 | Unicode-3.0 |
| Rust | icu_properties_data v2.3.0 | Unicode-3.0 |
| Rust | icu_provider v2.3.1 | Unicode-3.0 |
| Rust | ident_case v1.0.1 | MIT/Apache-2.0 |
| Rust | idna v1.1.0 | MIT OR Apache-2.0 |
| Rust | idna_adapter v1.2.2 | Apache-2.0 OR MIT |
| Rust | imap v3.0.0-alpha.15 | Apache-2.0 OR MIT |
| Rust | imap-proto v0.16.7 | MIT OR Apache-2.0 |
| Rust | indexmap v1.9.3 | Apache-2.0 OR MIT |
| Rust | indexmap v2.14.2 | Apache-2.0 OR MIT |
| Rust | infer v0.22.0 | MIT |
| Rust | inout v0.1.4 | MIT OR Apache-2.0 |
| Rust | ipnet v2.12.2 | MIT OR Apache-2.0 |
| Rust | itoa v1.0.18 | MIT OR Apache-2.0 |
| Rust | javascriptcore-rs v1.1.2 | MIT |
| Rust | javascriptcore-rs-sys v1.1.1 | MIT |
| Rust | jni v0.21.1 | MIT/Apache-2.0 |
| Rust | jni v0.22.4 | MIT OR Apache-2.0 |
| Rust | jni-macros v0.22.4 | MIT OR Apache-2.0 |
| Rust | jni-sys v0.3.1 | MIT OR Apache-2.0 |
| Rust | jni-sys v0.4.1 | MIT OR Apache-2.0 |
| Rust | jni-sys-macros v0.4.1 | MIT OR Apache-2.0 |
| Rust | js-sys v0.3.106 | MIT OR Apache-2.0 |
| Rust | json-patch v4.2.0 | MIT/Apache-2.0 |
| Rust | jsonptr v0.7.1 | MIT OR Apache-2.0 |
| Rust | keyboard-types v0.8.3 | MIT OR Apache-2.0 |
| Rust | keyring v3.6.3 | MIT OR Apache-2.0 |
| Rust | lazy_static v1.5.1 | MIT OR Apache-2.0 |
| Rust | lettre v0.11.24 | MIT |
| Rust | libappindicator v0.9.0 | Apache-2.0 OR MIT |
| Rust | libappindicator-sys v0.9.0 | Apache-2.0 OR MIT |
| Rust | libc v0.2.191 | MIT OR Apache-2.0 |
| Rust | libdbus-sys v0.2.7 | Apache-2.0/MIT |
| Rust | libloading v0.7.4 | ISC |
| Rust | libredox v0.1.25 | MIT |
| Rust | libsqlite3-sys v0.39.1 | MIT |
| Rust | linked-hash-map v0.5.6 | MIT/Apache-2.0 |
| Rust | linux-raw-sys v0.12.1 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT |
| Rust | litemap v0.8.3 | Unicode-3.0 |
| Rust | lock_api v0.4.14 | MIT OR Apache-2.0 |
| Rust | log v0.4.34 | MIT OR Apache-2.0 |
| Rust | lopdf v0.31.0 | MIT |
| Rust | lopdf v0.42.0 | MIT |
| Rust | mail-parser v0.11.9 | Apache-2.0 OR MIT |
| Rust | markup5ever v0.39.0 | MIT OR Apache-2.0 |
| Rust | md-5 v0.10.6 | MIT OR Apache-2.0 |
| Rust | md5 v0.7.0 | Apache-2.0/MIT |
| Rust | memchr v2.8.3 | Unlicense OR MIT |
| Rust | memmap2 v0.9.12 | MIT OR Apache-2.0 |
| Rust | memoffset v0.9.1 | MIT |
| Rust | mime v0.3.17 | MIT OR Apache-2.0 |
| Rust | minimal-lexical v0.2.1 | MIT/Apache-2.0 |
| Rust | minisign-verify v0.3.0 | MIT |
| Rust | miniz_oxide v0.8.9 | MIT OR Zlib OR Apache-2.0 |
| Rust | miniz_oxide v0.9.1 | MIT OR Zlib OR Apache-2.0 |
| Rust | mio v1.2.4 | MIT |
| Rust | muda v0.20.0 | Apache-2.0 OR MIT |
| Rust | multiversion_no_op v1.0.0 | Apache-2.0 OR MIT |
| Rust | ndk v0.9.0 | MIT OR Apache-2.0 |
| Rust | ndk-context v0.1.1 | MIT OR Apache-2.0 |
| Rust | ndk-sys v0.6.0+11769913 | MIT OR Apache-2.0 |
| Rust | new_debug_unreachable v1.0.6 | MIT |
| Rust | nix v0.31.3 | MIT |
| Rust | nom v7.1.3 | MIT |
| Rust | nom v8.0.0 | MIT |
| Rust | num v0.4.3 | MIT OR Apache-2.0 |
| Rust | num-bigint v0.4.8 | MIT OR Apache-2.0 |
| Rust | num-complex v0.4.6 | MIT OR Apache-2.0 |
| Rust | num-conv v0.2.2 | MIT OR Apache-2.0 |
| Rust | num-integer v0.1.47 | MIT OR Apache-2.0 |
| Rust | num-iter v0.1.46 | MIT OR Apache-2.0 |
| Rust | num-rational v0.4.2 | MIT OR Apache-2.0 |
| Rust | num-traits v0.2.19 | MIT OR Apache-2.0 |
| Rust | num_enum v0.7.6 | BSD-3-Clause OR MIT OR Apache-2.0 |
| Rust | num_enum_derive v0.7.6 | BSD-3-Clause OR MIT OR Apache-2.0 |
| Rust | objc2 v0.6.5 | MIT |
| Rust | objc2-app-kit v0.3.2 | Zlib OR Apache-2.0 OR MIT |
| Rust | objc2-cloud-kit v0.3.2 | Zlib OR Apache-2.0 OR MIT |
| Rust | objc2-core-data v0.3.2 | Zlib OR Apache-2.0 OR MIT |
| Rust | objc2-core-foundation v0.3.2 | Zlib OR Apache-2.0 OR MIT |
| Rust | objc2-core-graphics v0.3.2 | Zlib OR Apache-2.0 OR MIT |
| Rust | objc2-core-image v0.3.2 | Zlib OR Apache-2.0 OR MIT |
| Rust | objc2-core-location v0.3.2 | Zlib OR Apache-2.0 OR MIT |
| Rust | objc2-core-text v0.3.2 | Zlib OR Apache-2.0 OR MIT |
| Rust | objc2-encode v4.1.0 | MIT |
| Rust | objc2-exception-helper v0.1.1 | Zlib OR Apache-2.0 OR MIT |
| Rust | objc2-foundation v0.3.2 | MIT |
| Rust | objc2-osa-kit v0.3.2 | Zlib OR Apache-2.0 OR MIT |
| Rust | objc2-quartz-core v0.3.2 | Zlib OR Apache-2.0 OR MIT |
| Rust | objc2-security v0.3.2 | Zlib OR Apache-2.0 OR MIT |
| Rust | objc2-service-management v0.3.2 | Zlib OR Apache-2.0 OR MIT |
| Rust | objc2-ui-kit v0.3.2 | Zlib OR Apache-2.0 OR MIT |
| Rust | objc2-user-notifications v0.3.2 | Zlib OR Apache-2.0 OR MIT |
| Rust | objc2-web-kit v0.3.2 | Zlib OR Apache-2.0 OR MIT |
| Rust | once_cell v1.21.4 | MIT OR Apache-2.0 |
| Rust | opaque-debug v0.3.1 | MIT OR Apache-2.0 |
| Rust | openssl-probe v0.2.2 | MIT OR Apache-2.0 |
| Rust | option-ext v0.2.0 | MPL-2.0 |
| Rust | os_info v3.15.0 | MIT |
| Rust | osakit v0.3.1 | MIT OR Apache-2.0 |
| Rust | ouroboros v0.18.5 | MIT OR Apache-2.0 |
| Rust | ouroboros_macro v0.18.5 | MIT OR Apache-2.0 |
| Rust | owned_ttf_parser v0.19.0 | Apache-2.0 |
| Rust | pango v0.18.3 | MIT |
| Rust | pango-sys v0.18.0 | MIT |
| Rust | parking_lot v0.12.5 | MIT OR Apache-2.0 |
| Rust | parking_lot_core v0.9.12 | MIT OR Apache-2.0 |
| Rust | password-hash v0.5.0 | MIT OR Apache-2.0 |
| Rust | pdf-extract v0.12.1 | MIT |
| Rust | percent-encoding v2.3.2 | MIT OR Apache-2.0 |
| Rust | phf v0.12.1 | MIT |
| Rust | phf v0.13.1 | MIT |
| Rust | phf_codegen v0.13.1 | MIT |
| Rust | phf_generator v0.13.1 | MIT |
| Rust | phf_macros v0.13.1 | MIT |
| Rust | phf_shared v0.12.1 | MIT |
| Rust | phf_shared v0.13.1 | MIT |
| Rust | pin-project-lite v0.2.17 | Apache-2.0 OR MIT |
| Rust | pkg-config v0.3.34 | MIT OR Apache-2.0 |
| Rust | plist v1.10.2 | MIT |
| Rust | png v0.17.16 | MIT OR Apache-2.0 |
| Rust | png v0.18.1 | MIT OR Apache-2.0 |
| Rust | poly1305 v0.8.0 | Apache-2.0 OR MIT |
| Rust | pom v1.1.0 | MIT |
| Rust | pom v3.4.0 | MIT |
| Rust | postscript v0.14.1 | Apache-2.0/MIT |
| Rust | potential_utf v0.1.6 | Unicode-3.0 |
| Rust | powerfmt v0.2.1 | MIT OR Apache-2.0 |
| Rust | ppv-lite86 v0.2.21 | MIT OR Apache-2.0 |
| Rust | precomputed-hash v0.1.1 | MIT |
| Rust | printpdf v0.7.0 | MIT |
| Rust | proc-macro-crate v1.3.1 | MIT OR Apache-2.0 |
| Rust | proc-macro-crate v2.0.2 | MIT OR Apache-2.0 |
| Rust | proc-macro-crate v3.5.0 | MIT OR Apache-2.0 |
| Rust | proc-macro-error v1.0.4 | MIT OR Apache-2.0 |
| Rust | proc-macro-error-attr v1.0.4 | MIT OR Apache-2.0 |
| Rust | proc-macro2 v1.0.107 | MIT OR Apache-2.0 |
| Rust | proc-macro2-diagnostics v0.10.1 | MIT/Apache-2.0 |
| Rust | qrcode v0.14.1 | MIT OR Apache-2.0 |
| Rust | quick-xml v0.42.0 | MIT |
| Rust | quote v1.0.47 | MIT OR Apache-2.0 |
| Rust | quoted_printable v0.5.2 | 0BSD |
| Rust | r-efi v5.3.0 | MIT OR Apache-2.0 OR LGPL-2.1-or-later |
| Rust | r-efi v6.0.0 | MIT OR Apache-2.0 OR LGPL-2.1-or-later |
| Rust | rand v0.10.3 | MIT OR Apache-2.0 |
| Rust | rand v0.9.5 | MIT OR Apache-2.0 |
| Rust | rand_chacha v0.9.0 | MIT OR Apache-2.0 |
| Rust | rand_core v0.10.1 | MIT OR Apache-2.0 |
| Rust | rand_core v0.6.4 | MIT OR Apache-2.0 |
| Rust | rand_core v0.9.5 | MIT OR Apache-2.0 |
| Rust | rangemap v1.8.0 | MIT/Apache-2.0 |
| Rust | raw-window-handle v0.6.2 | MIT OR Apache-2.0 OR Zlib |
| Rust | redox_syscall v0.5.18 | MIT |
| Rust | redox_users v0.5.3 | MIT |
| Rust | regex v1.13.1 | MIT OR Apache-2.0 |
| Rust | regex-automata v0.4.18 | MIT OR Apache-2.0 |
| Rust | regex-syntax v0.8.11 | MIT OR Apache-2.0 |
| Rust | reqwest v0.13.5 | MIT OR Apache-2.0 |
| Rust | rfd v0.16.0 | MIT |
| Rust | ring v0.17.14 | Apache-2.0 AND ISC |
| Rust | rsqlite-vfs v0.1.1 | MIT |
| Rust | rusqlite v0.41.1 | MIT |
| Rust | rustc-hash v2.1.3 | Apache-2.0 OR MIT |
| Rust | rustc_version v0.4.1 | MIT OR Apache-2.0 |
| Rust | rustix v1.1.5 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT |
| Rust | rustls v0.23.46 | Apache-2.0 OR ISC OR MIT |
| Rust | rustls-native-certs v0.8.5 | Apache-2.0 OR ISC OR MIT |
| Rust | rustls-pki-types v1.15.1 | MIT OR Apache-2.0 |
| Rust | rustls-platform-verifier v0.7.1 | MIT OR Apache-2.0 |
| Rust | rustls-platform-verifier-android v0.2.0 | MIT OR Apache-2.0 |
| Rust | rustls-webpki v0.103.16 | ISC |
| Rust | rustversion v1.0.23 | MIT OR Apache-2.0 |
| Rust | same-file v1.0.6 | Unlicense/MIT |
| Rust | schannel v0.1.30 | MIT |
| Rust | schemars v0.8.22 | MIT |
| Rust | schemars_derive v0.8.22 | MIT |
| Rust | scopeguard v1.2.0 | MIT OR Apache-2.0 |
| Rust | security-framework v2.11.1 | MIT OR Apache-2.0 |
| Rust | security-framework v3.7.0 | MIT OR Apache-2.0 |
| Rust | security-framework-sys v2.17.0 | MIT OR Apache-2.0 |
| Rust | selectors v0.38.0 | MPL-2.0 |
| Rust | semver v1.0.28 | MIT OR Apache-2.0 |
| Rust | serde v1.0.229 | MIT OR Apache-2.0 |
| Rust | serde-untagged v0.1.9 | MIT OR Apache-2.0 |
| Rust | serde_core v1.0.229 | MIT OR Apache-2.0 |
| Rust | serde_derive v1.0.229 | MIT OR Apache-2.0 |
| Rust | serde_derive_internals v0.29.1 | MIT OR Apache-2.0 |
| Rust | serde_json v1.0.154 | MIT OR Apache-2.0 |
| Rust | serde_repr v0.1.21 | MIT OR Apache-2.0 |
| Rust | serde_spanned v0.6.9 | MIT OR Apache-2.0 |
| Rust | serde_spanned v1.1.2 | MIT OR Apache-2.0 |
| Rust | serde_with v3.24.0 | MIT OR Apache-2.0 |
| Rust | serde_with_macros v3.24.0 | MIT OR Apache-2.0 |
| Rust | serialize-to-javascript v0.1.2 | MIT OR Apache-2.0 |
| Rust | serialize-to-javascript-impl v0.1.2 | MIT OR Apache-2.0 |
| Rust | servo_arc v0.4.3 | MIT OR Apache-2.0 |
| Rust | sha1 v0.10.7 | MIT OR Apache-2.0 |
| Rust | sha2 v0.10.9 | MIT OR Apache-2.0 |
| Rust | shlex v2.0.1 | MIT OR Apache-2.0 |
| Rust | simd-adler32 v0.3.10 | MIT |
| Rust | simd_cesu8 v1.2.0 | Apache-2.0 OR MIT |
| Rust | simdutf8 v0.1.5 | MIT OR Apache-2.0 |
| Rust | siphasher v1.0.4 | MIT OR Apache-2.0 |
| Rust | slab v0.4.12 | MIT |
| Rust | smallvec v1.16.3 | MIT OR Apache-2.0 |
| Rust | smappservice-rs v0.1.3 | MIT |
| Rust | socket2 v0.6.5 | MIT OR Apache-2.0 |
| Rust | softbuffer v0.4.8 | MIT OR Apache-2.0 |
| Rust | soup3 v0.5.0 | MIT |
| Rust | soup3-sys v0.5.0 | MIT |
| Rust | sqlite-wasm-rs v0.5.5 | MIT |
| Rust | stable_deref_trait v1.2.1 | MIT OR Apache-2.0 |
| Rust | static_assertions v1.1.0 | MIT OR Apache-2.0 |
| Rust | static_vcruntime v3.0.0 | MIT OR Apache-2.0 OR Zlib |
| Rust | string_cache v0.9.0 | MIT OR Apache-2.0 |
| Rust | string_cache_codegen v0.6.1 | MIT OR Apache-2.0 |
| Rust | stringprep v0.1.5 | MIT/Apache-2.0 |
| Rust | strsim v0.11.1 | MIT |
| Rust | subtle v2.6.1 | BSD-3-Clause |
| Rust | swift-rs v1.0.9 | MIT OR Apache-2.0 |
| Rust | syn v1.0.109 | MIT OR Apache-2.0 |
| Rust | syn v2.0.119 | MIT OR Apache-2.0 |
| Rust | syn v3.0.9 | MIT OR Apache-2.0 |
| Rust | sync_wrapper v1.0.2 | Apache-2.0 |
| Rust | synstructure v0.14.0 | MIT |
| Rust | system-configuration v0.7.0 | MIT OR Apache-2.0 |
| Rust | system-configuration-sys v0.6.0 | MIT OR Apache-2.0 |
| Rust | system-deps v6.2.2 | MIT OR Apache-2.0 |
| Rust | tao v0.37.1 | Apache-2.0 |
| Rust | tao-macros v0.1.4 | MIT OR Apache-2.0 |
| Rust | tar v0.4.46 | MIT OR Apache-2.0 |
| Rust | target-lexicon v0.12.16 | Apache-2.0 WITH LLVM-exception |
| Rust | tauri v2.12.4 | Apache-2.0 OR MIT |
| Rust | tauri-build v2.7.3 | Apache-2.0 OR MIT |
| Rust | tauri-codegen v2.7.3 | Apache-2.0 OR MIT |
| Rust | tauri-macros v2.7.3 | Apache-2.0 OR MIT |
| Rust | tauri-plugin v2.7.2 | Apache-2.0 OR MIT |
| Rust | tauri-plugin-autostart v2.7.0 | Apache-2.0 OR MIT |
| Rust | tauri-plugin-dialog v2.8.3 | Apache-2.0 OR MIT |
| Rust | tauri-plugin-fs v2.7.1 | Apache-2.0 OR MIT |
| Rust | tauri-plugin-updater v2.14.1 | Apache-2.0 OR MIT |
| Rust | tauri-runtime v2.12.2 | Apache-2.0 OR MIT |
| Rust | tauri-runtime-wry v2.12.2 | Apache-2.0 OR MIT |
| Rust | tauri-utils v2.10.2 | Apache-2.0 OR MIT |
| Rust | tauri-winres v0.3.7 | MIT |
| Rust | tempfile v3.27.0 | MIT OR Apache-2.0 |
| Rust | tendril v0.5.1 | MIT OR Apache-2.0 |
| Rust | thiserror v1.0.69 | MIT OR Apache-2.0 |
| Rust | thiserror v2.0.21 | MIT OR Apache-2.0 |
| Rust | thiserror-impl v1.0.69 | MIT OR Apache-2.0 |
| Rust | thiserror-impl v2.0.21 | MIT OR Apache-2.0 |
| Rust | time v0.3.55 | MIT OR Apache-2.0 |
| Rust | time-core v0.1.9 | MIT OR Apache-2.0 |
| Rust | time-macros v0.2.32 | MIT OR Apache-2.0 |
| Rust | tinystr v0.8.4 | Unicode-3.0 |
| Rust | tinyvec v1.13.3 | Zlib OR Apache-2.0 OR MIT |
| Rust | tokio v1.54.1 | MIT |
| Rust | tokio-rustls v0.26.6 | MIT OR Apache-2.0 |
| Rust | tokio-util v0.7.20 | MIT |
| Rust | toml v0.8.2 | MIT OR Apache-2.0 |
| Rust | toml v1.1.8+spec-1.1.0 | MIT OR Apache-2.0 |
| Rust | toml_datetime v0.6.3 | MIT OR Apache-2.0 |
| Rust | toml_datetime v1.1.2+spec-1.1.0 | MIT OR Apache-2.0 |
| Rust | toml_edit v0.19.15 | MIT OR Apache-2.0 |
| Rust | toml_edit v0.20.2 | MIT OR Apache-2.0 |
| Rust | toml_edit v0.25.17+spec-1.1.0 | MIT OR Apache-2.0 |
| Rust | toml_parser v1.1.5+spec-1.1.0 | MIT OR Apache-2.0 |
| Rust | toml_writer v1.1.3+spec-1.1.0 | MIT OR Apache-2.0 |
| Rust | tower v0.5.3 | MIT |
| Rust | tower-http v0.6.11 | MIT |
| Rust | tower-layer v0.3.3 | MIT |
| Rust | tower-service v0.3.3 | MIT |
| Rust | tracing v0.1.44 | MIT |
| Rust | tracing-core v0.1.36 | MIT |
| Rust | tray-icon v0.25.1 | MIT OR Apache-2.0 |
| Rust | try-lock v0.2.5 | MIT |
| Rust | ttf-parser v0.19.2 | MIT OR Apache-2.0 |
| Rust | ttf-parser v0.25.1 | MIT OR Apache-2.0 |
| Rust | tungstenite v0.28.0 | MIT OR Apache-2.0 |
| Rust | type1-encoding-parser v0.1.1 | MIT |
| Rust | typed-path v0.13.0 | MIT OR Apache-2.0 |
| Rust | typeid v1.0.3 | MIT OR Apache-2.0 |
| Rust | typenum v1.20.1 | MIT OR Apache-2.0 |
| Rust | unicode-bidi v0.3.18 | MIT OR Apache-2.0 |
| Rust | unicode-ident v1.0.27 | (MIT OR Apache-2.0) AND Unicode-3.0 |
| Rust | unicode-normalization v0.1.26 | (MIT OR Apache-2.0) AND Unicode-3.0 |
| Rust | unicode-properties v0.1.4 | MIT/Apache-2.0 |
| Rust | unicode-segmentation v1.13.3 | MIT OR Apache-2.0 |
| Rust | universal-hash v0.5.1 | MIT OR Apache-2.0 |
| Rust | untrusted v0.9.0 | ISC |
| Rust | ureq v2.12.1 | MIT OR Apache-2.0 |
| Rust | url v2.5.9 | MIT OR Apache-2.0 |
| Rust | urlpattern v0.6.0 | MIT |
| Rust | utf-8 v0.7.6 | MIT OR Apache-2.0 |
| Rust | utf8_iter v1.0.4 | Apache-2.0 OR MIT |
| Rust | uuid v1.28.0 | Apache-2.0 OR MIT |
| Rust | vcpkg v0.2.15 | MIT/Apache-2.0 |
| Rust | version-compare v0.2.1 | MIT |
| Rust | version_check v0.9.5 | MIT/Apache-2.0 |
| Rust | vswhom v0.1.0 | MIT |
| Rust | vswhom-sys v0.1.3 | MIT |
| Rust | walkdir v2.5.0 | Unlicense/MIT |
| Rust | want v0.3.2 | MIT |
| Rust | wasi v0.11.1+wasi-snapshot-preview1 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT |
| Rust | wasip2 v1.0.4+wasi-0.2.12 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT |
| Rust | wasm-bindgen v0.2.129 | MIT OR Apache-2.0 |
| Rust | wasm-bindgen-futures v0.4.79 | MIT OR Apache-2.0 |
| Rust | wasm-bindgen-macro v0.2.129 | MIT OR Apache-2.0 |
| Rust | wasm-bindgen-macro-support v0.2.129 | MIT OR Apache-2.0 |
| Rust | wasm-bindgen-shared v0.2.129 | MIT OR Apache-2.0 |
| Rust | wasm-streams v0.5.0 | MIT OR Apache-2.0 |
| Rust | web-sys v0.3.106 | MIT OR Apache-2.0 |
| Rust | web-time v1.1.0 | MIT OR Apache-2.0 |
| Rust | web_atoms v0.2.6 | MIT OR Apache-2.0 |
| Rust | webkit2gtk v2.0.2 | MIT |
| Rust | webkit2gtk-sys v2.0.2 | MIT |
| Rust | webpki-root-certs v1.0.11 | CDLA-Permissive-2.0 |
| Rust | webpki-roots v0.26.11 | CDLA-Permissive-2.0 |
| Rust | webpki-roots v1.0.10 | CDLA-Permissive-2.0 |
| Rust | webview2-com v0.39.1 | MIT |
| Rust | webview2-com-macros v0.8.1 | MIT |
| Rust | webview2-com-sys v0.39.1 | MIT |
| Rust | weezl v0.1.12 | MIT OR Apache-2.0 |
| Rust | winapi v0.3.9 | MIT/Apache-2.0 |
| Rust | winapi-i686-pc-windows-gnu v0.4.0 | MIT/Apache-2.0 |
| Rust | winapi-util v0.1.11 | Unlicense OR MIT |
| Rust | winapi-x86_64-pc-windows-gnu v0.4.0 | MIT/Apache-2.0 |
| Rust | window-vibrancy v0.8.1 | Apache-2.0 OR MIT |
| Rust | windows v0.61.3 | MIT OR Apache-2.0 |
| Rust | windows v0.62.2 | MIT OR Apache-2.0 |
| Rust | windows-collections v0.2.0 | MIT OR Apache-2.0 |
| Rust | windows-collections v0.3.2 | MIT OR Apache-2.0 |
| Rust | windows-core v0.61.2 | MIT OR Apache-2.0 |
| Rust | windows-core v0.62.2 | MIT OR Apache-2.0 |
| Rust | windows-future v0.2.1 | MIT OR Apache-2.0 |
| Rust | windows-future v0.3.2 | MIT OR Apache-2.0 |
| Rust | windows-implement v0.60.2 | MIT OR Apache-2.0 |
| Rust | windows-interface v0.59.3 | MIT OR Apache-2.0 |
| Rust | windows-link v0.1.3 | MIT OR Apache-2.0 |
| Rust | windows-link v0.2.1 | MIT OR Apache-2.0 |
| Rust | windows-numerics v0.2.0 | MIT OR Apache-2.0 |
| Rust | windows-numerics v0.3.1 | MIT OR Apache-2.0 |
| Rust | windows-registry v0.6.1 | MIT OR Apache-2.0 |
| Rust | windows-result v0.3.4 | MIT OR Apache-2.0 |
| Rust | windows-result v0.4.1 | MIT OR Apache-2.0 |
| Rust | windows-strings v0.4.2 | MIT OR Apache-2.0 |
| Rust | windows-strings v0.5.1 | MIT OR Apache-2.0 |
| Rust | windows-sys v0.45.0 | MIT OR Apache-2.0 |
| Rust | windows-sys v0.52.0 | MIT OR Apache-2.0 |
| Rust | windows-sys v0.59.0 | MIT OR Apache-2.0 |
| Rust | windows-sys v0.60.2 | MIT OR Apache-2.0 |
| Rust | windows-sys v0.61.2 | MIT OR Apache-2.0 |
| Rust | windows-targets v0.42.2 | MIT OR Apache-2.0 |
| Rust | windows-targets v0.52.6 | MIT OR Apache-2.0 |
| Rust | windows-targets v0.53.5 | MIT OR Apache-2.0 |
| Rust | windows-threading v0.1.0 | MIT OR Apache-2.0 |
| Rust | windows-threading v0.2.1 | MIT OR Apache-2.0 |
| Rust | windows-version v0.1.7 | MIT OR Apache-2.0 |
| Rust | windows_aarch64_gnullvm v0.42.2 | MIT OR Apache-2.0 |
| Rust | windows_aarch64_gnullvm v0.52.6 | MIT OR Apache-2.0 |
| Rust | windows_aarch64_gnullvm v0.53.1 | MIT OR Apache-2.0 |
| Rust | windows_aarch64_msvc v0.42.2 | MIT OR Apache-2.0 |
| Rust | windows_aarch64_msvc v0.52.6 | MIT OR Apache-2.0 |
| Rust | windows_aarch64_msvc v0.53.1 | MIT OR Apache-2.0 |
| Rust | windows_i686_gnu v0.42.2 | MIT OR Apache-2.0 |
| Rust | windows_i686_gnu v0.52.6 | MIT OR Apache-2.0 |
| Rust | windows_i686_gnu v0.53.1 | MIT OR Apache-2.0 |
| Rust | windows_i686_gnullvm v0.52.6 | MIT OR Apache-2.0 |
| Rust | windows_i686_gnullvm v0.53.1 | MIT OR Apache-2.0 |
| Rust | windows_i686_msvc v0.42.2 | MIT OR Apache-2.0 |
| Rust | windows_i686_msvc v0.52.6 | MIT OR Apache-2.0 |
| Rust | windows_i686_msvc v0.53.1 | MIT OR Apache-2.0 |
| Rust | windows_x86_64_gnu v0.42.2 | MIT OR Apache-2.0 |
| Rust | windows_x86_64_gnu v0.52.6 | MIT OR Apache-2.0 |
| Rust | windows_x86_64_gnu v0.53.1 | MIT OR Apache-2.0 |
| Rust | windows_x86_64_gnullvm v0.42.2 | MIT OR Apache-2.0 |
| Rust | windows_x86_64_gnullvm v0.52.6 | MIT OR Apache-2.0 |
| Rust | windows_x86_64_gnullvm v0.53.1 | MIT OR Apache-2.0 |
| Rust | windows_x86_64_msvc v0.42.2 | MIT OR Apache-2.0 |
| Rust | windows_x86_64_msvc v0.52.6 | MIT OR Apache-2.0 |
| Rust | windows_x86_64_msvc v0.53.1 | MIT OR Apache-2.0 |
| Rust | winnow v0.5.40 | MIT |
| Rust | winnow v1.0.4 | MIT |
| Rust | winreg v0.56.0 | MIT |
| Rust | wit-bindgen v0.57.1 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT |
| Rust | writeable v0.6.4 | Unicode-3.0 |
| Rust | wry v0.57.0 | Apache-2.0 OR MIT |
| Rust | x11 v2.21.0 | MIT |
| Rust | x11-dl v2.21.0 | MIT |
| Rust | x11rb v0.13.2 | MIT OR Apache-2.0 |
| Rust | x11rb-protocol v0.13.2 | MIT OR Apache-2.0 |
| Rust | xattr v1.6.1 | MIT OR Apache-2.0 |
| Rust | xkbcommon v0.9.0 | MIT |
| Rust | xkeysym v0.2.1 | MIT OR Apache-2.0 OR Zlib |
| Rust | yansi v1.0.1 | MIT OR Apache-2.0 |
| Rust | yoke v0.8.3 | Unicode-3.0 |
| Rust | yoke-derive v0.8.4 | Unicode-3.0 |
| Rust | zerocopy v0.8.63 | BSD-2-Clause OR Apache-2.0 OR MIT |
| Rust | zerocopy-derive v0.8.63 | BSD-2-Clause OR Apache-2.0 OR MIT |
| Rust | zerofrom v0.1.8 | Unicode-3.0 |
| Rust | zerofrom-derive v0.1.8 | Unicode-3.0 |
| Rust | zeroize v1.9.1 | Apache-2.0 OR MIT |
| Rust | zeroize_derive v1.5.0 | Apache-2.0 OR MIT |
| Rust | zerotrie v0.2.5 | Unicode-3.0 |
| Rust | zerovec v0.11.8 | Unicode-3.0 |
| Rust | zerovec-derive v0.11.6 | Unicode-3.0 |
| Rust | zip v9.1.3 | MIT |
| Rust | zlib-rs v0.6.8 | Zlib |
| Rust | zmij v1.0.23 | MIT |
| Rust | zopfli v0.8.4 | Apache-2.0 |
| npm | @babel/runtime v7.29.10 | MIT |
| npm | @fontsource-variable/inter v5.3.0 | OFL-1.1 |
| npm | @fontsource-variable/jetbrains-mono v5.3.0 | OFL-1.1 |
| npm | @react-three/fiber v9.8.2 | MIT |
| npm | @tauri-apps/api v2.12.4 | Apache-2.0 OR MIT |
| npm | @types/earcut v3.0.0 | MIT |
| npm | @types/react v19.3.0 | MIT |
| npm | @types/react-reconciler v0.28.9 | MIT |
| npm | @types/webxr v0.5.24 | MIT |
| npm | @webgpu/types v0.1.74 | BSD-3-Clause |
| npm | @xmldom/xmldom v0.8.15 | MIT |
| npm | base64-js v1.5.1 | MIT |
| npm | buffer v6.0.3 | MIT |
| npm | colord v2.14.0 | MIT |
| npm | csstype v3.2.3 | MIT |
| npm | earcut v3.2.4 | ISC |
| npm | eventemitter3 v5.0.4 | MIT |
| npm | gifuct-js v2.1.2 | MIT |
| npm | ieee754 v1.2.1 | BSD-3-Clause |
| npm | ismobilejs v1.1.1 | MIT |
| npm | its-fine v2.1.1 | MIT |
| npm | js-binary-schema-parser v2.0.3 | MIT |
| npm | lucide-react v1.60.0 | ISC |
| npm | parse-svg-path v0.2.0 | MIT |
| npm | pixi.js v8.23.0 | MIT |
| npm | react v19.3.1 | MIT |
| npm | react-dom v19.3.1 | MIT |
| npm | react-use-measure v2.1.7 | MIT |
| npm | scheduler v0.28.0 | MIT |
| npm | suspend-react v0.1.3 | MIT |
| npm | three v0.187.0 | MIT |
| npm | tiny-lru v11.4.7 | BSD-3-Clause |
| npm | use-sync-external-store v1.7.0 | MIT |
| npm | zustand v5.1.0 | MIT |
