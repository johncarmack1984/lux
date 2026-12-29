# Changelog

## [1.18.7](https://github.com/johncarmack1984/lux/compare/v1.18.6...v1.18.7) (2026-12-29)


### Bug Fixes

* **deps:** clear 1 RustSec findings (ecdsa) ([#390](https://github.com/johncarmack1984/lux/issues/390)) ([a6f0c8d](https://github.com/johncarmack1984/lux/commit/a6f0c8dbdd9cd23f9f247b5215279344462e599e))
* **deps:** clear 2 RustSec findings (field-offset, zbus, zbus_macros) ([#403](https://github.com/johncarmack1984/lux/issues/403)) ([b3674fc](https://github.com/johncarmack1984/lux/commit/b3674fce343a2d18259cedfde5c8756423246656))
* **deps:** clear 3 RustSec findings (serde, serde_core, serde_derive) ([#389](https://github.com/johncarmack1984/lux/issues/389)) ([4bf5dec](https://github.com/johncarmack1984/lux/commit/4bf5dec655b44a57fc2e9ebeb8e98b40dfa10a12))
* **deps:** clear RUSTSEC-2026-0694 (ws_stream_tungstenite 0.15.0 -&gt; 0.15.1) ([#397](https://github.com/johncarmack1984/lux/issues/397)) ([37b91df](https://github.com/johncarmack1984/lux/commit/37b91dfdffe98bc67f942fc3fb78ce573af8c41a))
* **deps:** clear RUSTSEC-2026-0724 (zbus 5.18.0 -&gt; 5.19.0) ([#402](https://github.com/johncarmack1984/lux/issues/402)) ([1e5fd36](https://github.com/johncarmack1984/lux/commit/1e5fd3617852bb799045409dba0ad07baaee7342))

## [1.18.6](https://github.com/johncarmack1984/lux/compare/v1.18.5...v1.18.6) (2026-12-07)


### Bug Fixes

* **deps:** clear 1 RustSec findings (pin-project-lite) ([#382](https://github.com/johncarmack1984/lux/issues/382)) ([a09eeb6](https://github.com/johncarmack1984/lux/commit/a09eeb6ac9492c8f46ff1641d33d10171ac314c7))
* **deps:** clear 2 RustSec findings (serde_json) ([#386](https://github.com/johncarmack1984/lux/issues/386)) ([9d957eb](https://github.com/johncarmack1984/lux/commit/9d957ebe5172d7a3cdc855f67bc4ab4974eff345))
* **deps:** move rustls to aws-lc-rs, since 0.23.48 deprecates its ring provider ([#387](https://github.com/johncarmack1984/lux/issues/387)) ([1a0f7ad](https://github.com/johncarmack1984/lux/commit/1a0f7adc66b41991c895e38d45abb29baa375048))

## [1.18.5](https://github.com/johncarmack1984/lux/compare/v1.18.4...v1.18.5) (2026-12-01)


### Bug Fixes

* **deps:** clear 2 RustSec findings (sha2) ([#379](https://github.com/johncarmack1984/lux/issues/379)) ([f008975](https://github.com/johncarmack1984/lux/commit/f008975ce5e1f9948e6e48934dc256a6c2e20707))
* **deps:** clear RUSTSEC-2026-0592 (url 2.5.8 -&gt; 2.5.9) ([#373](https://github.com/johncarmack1984/lux/issues/373)) ([3e54f6f](https://github.com/johncarmack1984/lux/commit/3e54f6f9c2e9efaadee361419c93144549e0ec51))
* **deps:** clear RUSTSEC-2026-0594 (cookie 0.18.1 -&gt; 0.18.3) ([#375](https://github.com/johncarmack1984/lux/issues/375)) ([b6c3983](https://github.com/johncarmack1984/lux/commit/b6c3983398cf08b9ab2548392a975e56442d11ea))
* **deps:** clear RUSTSEC-2026-0620 (curve25519-dalek 5.0.0 -&gt; 5.1.0) ([#378](https://github.com/johncarmack1984/lux/issues/378)) ([b7ee011](https://github.com/johncarmack1984/lux/commit/b7ee01106a78468e2ac2670538274201faee8fc0))
* **deps:** clear RUSTSEC-2026-0620 (jsonwebtoken 11 -&gt; 12) ([#380](https://github.com/johncarmack1984/lux/issues/380)) ([20c1d80](https://github.com/johncarmack1984/lux/commit/20c1d8043b46d197b34b1f64c0837c43df030a07))

## [1.18.4](https://github.com/johncarmack1984/lux/compare/v1.18.3...v1.18.4) (2026-11-03)


### Bug Fixes

* **deps:** clear 1 RustSec findings (async-executor) ([#362](https://github.com/johncarmack1984/lux/issues/362)) ([9b6457f](https://github.com/johncarmack1984/lux/commit/9b6457fe0e142120e057766e62ba37df8af487e0))

## [1.18.3](https://github.com/johncarmack1984/lux/compare/v1.18.2...v1.18.3) (2026-10-24)


### Bug Fixes

* **apple-auth:** sign one client secret an hour and reuse it ([#351](https://github.com/johncarmack1984/lux/issues/351)) ([d32b2b1](https://github.com/johncarmack1984/lux/commit/d32b2b153d43b3a03e86e2bddbcc914fa81bc0b8))
* **apple-auth:** spend each Apple identity token once ([#353](https://github.com/johncarmack1984/lux/issues/353)) ([45b03e2](https://github.com/johncarmack1984/lux/commit/45b03e2bed84ef88d7e5de330742a6d6e97165a6))

## [1.18.2](https://github.com/johncarmack1984/lux/compare/v1.18.1...v1.18.2) (2026-10-24)


### Bug Fixes

* **deps:** clear 2 RustSec findings (rustls-webpki, webpki-root-certs) ([#347](https://github.com/johncarmack1984/lux/issues/347)) ([a73f442](https://github.com/johncarmack1984/lux/commit/a73f44203663795fd8add56f3dd1ec6b20fbf0b1))
* **deps:** clear RUSTSEC-2026-0385 (ctutils 0.4.2 -&gt; 0.4.5) ([#348](https://github.com/johncarmack1984/lux/issues/348)) ([c409634](https://github.com/johncarmack1984/lux/commit/c409634cfc27cbabbe48e09c39c5015a9e3d1045))

## [1.18.1](https://github.com/johncarmack1984/lux/compare/v1.18.0...v1.18.1) (2026-10-19)


### Bug Fixes

* **deps:** build the updater without zip, whose releases before 9.0.3 are yanked ([#340](https://github.com/johncarmack1984/lux/issues/340)) ([7a894e9](https://github.com/johncarmack1984/lux/commit/7a894e98153d9aaa6d22c8845008269f7a78fa88))
* **deps:** clear 4 RustSec findings (rustls) ([#339](https://github.com/johncarmack1984/lux/issues/339)) ([49b2f8d](https://github.com/johncarmack1984/lux/commit/49b2f8d627f57da01025ddc374203592a60d6e34))
* **node:** keep nusb's claim errors out of the journal ([#346](https://github.com/johncarmack1984/lux/issues/346)) ([b2e4dfb](https://github.com/johncarmack1984/lux/commit/b2e4dfb0133dfaba8d07ca85e8791035e1d5c995))

## [1.18.0](https://github.com/johncarmack1984/lux/compare/v1.17.1...v1.18.0) (2026-10-13)


### Features

* **node:** drive an Enttec Open DMX USB directly ([#337](https://github.com/johncarmack1984/lux/issues/337)) ([2f44719](https://github.com/johncarmack1984/lux/commit/2f44719a4fa83974707daa4280f340277140d6a7))

## [1.17.1](https://github.com/johncarmack1984/lux/compare/v1.17.0...v1.17.1) (2026-10-13)


### Bug Fixes

* **node:** stop render ticks from cancelling the MQTT connect ([#335](https://github.com/johncarmack1984/lux/issues/335)) ([01bdab0](https://github.com/johncarmack1984/lux/commit/01bdab0d116841c902515dd7ac20dc63d6ec4c37))

## [1.17.0](https://github.com/johncarmack1984/lux/compare/v1.16.2...v1.17.0) (2026-10-09)


### Features

* **node:** run lux-node on macOS as a launchd daemon ([#330](https://github.com/johncarmack1984/lux/issues/330)) ([2dfa6a2](https://github.com/johncarmack1984/lux/commit/2dfa6a205df332a8fd3ec2056b92458e171d59aa))

## [1.16.2](https://github.com/johncarmack1984/lux/compare/v1.16.1...v1.16.2) (2026-10-05)


### Bug Fixes

* **node:** let install upgrade a running service ([#327](https://github.com/johncarmack1984/lux/issues/327)) ([d243a7e](https://github.com/johncarmack1984/lux/commit/d243a7e9ae5ee8ef10494d1a2636c1e4e05a36ae))

## [1.16.1](https://github.com/johncarmack1984/lux/compare/v1.16.0...v1.16.1) (2026-10-05)


### Bug Fixes

* **ctl:** stop reconnecting devices from reverting the lights ([#324](https://github.com/johncarmack1984/lux/issues/324)) ([6368fe1](https://github.com/johncarmack1984/lux/commit/6368fe1a0cc05a9d7d2857c771a299705863cdce))

## [1.16.0](https://github.com/johncarmack1984/lux/compare/v1.15.2...v1.16.0) (2026-08-24)


### Features

* **shared-control:** give guests the owner's fixtures view ([#288](https://github.com/johncarmack1984/lux/issues/288)) ([f3dee8e](https://github.com/johncarmack1984/lux/commit/f3dee8e900f48be24205fed437ac642b4b09934b))

## [1.15.2](https://github.com/johncarmack1984/lux/compare/v1.15.1...v1.15.2) (2026-08-23)


### Bug Fixes

* **desktop:** poll the buffer while a scene fade is in flight ([#284](https://github.com/johncarmack1984/lux/issues/284)) ([b0216a2](https://github.com/johncarmack1984/lux/commit/b0216a2e3be625b0473dc3324fdc86be6f7cefd8))
* **node:** send E1.31 stream-terminated packets on SIGTERM ([#285](https://github.com/johncarmack1984/lux/issues/285)) ([d3b13e6](https://github.com/johncarmack1984/lux/commit/d3b13e69dab17fa5453d591210e4db64ed47b75b))

## [1.15.1](https://github.com/johncarmack1984/lux/compare/v1.15.0...v1.15.1) (2026-08-23)


### Bug Fixes

* **desktop:** follow the shared desk live and highlight presets on click ([#282](https://github.com/johncarmack1984/lux/issues/282)) ([693b06c](https://github.com/johncarmack1984/lux/commit/693b06c4b127dc1a75c0cd115e08be8e67a5355a))

## [1.15.0](https://github.com/johncarmack1984/lux/compare/v1.14.2...v1.15.0) (2026-08-23)


### Features

* **shared-control:** let guests recall scenes on a shared desk ([#280](https://github.com/johncarmack1984/lux/issues/280)) ([30855ad](https://github.com/johncarmack1984/lux/commit/30855adcd906373b1709ec77a559ddf000d88a15))

## [1.14.2](https://github.com/johncarmack1984/lux/compare/v1.14.1...v1.14.2) (2026-08-17)


### Bug Fixes

* **desktop:** poll the buffer when remote peers are connected ([#278](https://github.com/johncarmack1984/lux/issues/278)) ([3ac56a9](https://github.com/johncarmack1984/lux/commit/3ac56a9c628051a2a4a43c6a37808285d0202e9e))

## [1.14.1](https://github.com/johncarmack1984/lux/compare/v1.14.0...v1.14.1) (2026-08-11)


### Bug Fixes

* **account:** deleting an account disconnects Planning Center and its devices ([#274](https://github.com/johncarmack1984/lux/issues/274)) ([5a2eb2d](https://github.com/johncarmack1984/lux/commit/5a2eb2d4a5c560e0dd6e644b91655d757512c05c))

## [1.14.0](https://github.com/johncarmack1984/lux/compare/v1.13.1...v1.14.0) (2026-08-10)


### Features

* **bridge:** read Planning Center plans from a /plan route ([#270](https://github.com/johncarmack1984/lux/issues/270)) ([13e7427](https://github.com/johncarmack1984/lux/commit/13e7427f2905f8f5b494afddc81623420cffde8e))

## [1.13.1](https://github.com/johncarmack1984/lux/compare/v1.13.0...v1.13.1) (2026-08-08)


### Bug Fixes

* **ios:** raise minimum iOS version to 15.0 ([#266](https://github.com/johncarmack1984/lux/issues/266)) ([8890d0b](https://github.com/johncarmack1984/lux/commit/8890d0b46239d46c2cc1a40391f55b594c308fa6))

## [1.13.0](https://github.com/johncarmack1984/lux/compare/v1.12.0...v1.13.0) (2026-08-07)


### Features

* **bridge:** read Planning Center plans and follow them live ([#264](https://github.com/johncarmack1984/lux/issues/264)) ([0229c0c](https://github.com/johncarmack1984/lux/commit/0229c0cbd39665e6cd68c7a73ebb97d8796f719b))
* **scenes:** save a look and recall it with a fade ([#262](https://github.com/johncarmack1984/lux/issues/262)) ([51589b8](https://github.com/johncarmack1984/lux/commit/51589b8260f3e4941824ea80abc87b1b78af506e))

## [1.12.0](https://github.com/johncarmack1984/lux/compare/v1.11.0...v1.12.0) (2026-07-28)


### Features

* **desktop:** fixture color presets ([#257](https://github.com/johncarmack1984/lux/issues/257)) ([f0d5285](https://github.com/johncarmack1984/lux/commit/f0d5285ea591ec9575b49d1713e376aafb92d056))

## [1.11.0](https://github.com/johncarmack1984/lux/compare/v1.10.0...v1.11.0) (2026-07-26)


### Features

* **desktop:** web Sign in with Apple client ([#252](https://github.com/johncarmack1984/lux/issues/252)) ([cdd6955](https://github.com/johncarmack1984/lux/commit/cdd69557a677613a6204c99a534aae1b1361a5c5))

## [1.10.0](https://github.com/johncarmack1984/lux/compare/v1.9.2...v1.10.0) (2026-07-23)


### Features

* **apple-auth:** web Sign in with Apple — backend + domain (dark) ([#248](https://github.com/johncarmack1984/lux/issues/248)) ([d49c407](https://github.com/johncarmack1984/lux/commit/d49c40797b872251295ecae8df65e8c36626e0cf))


### Bug Fixes

* **apple-auth:** install the crypto provider before building test clients ([#251](https://github.com/johncarmack1984/lux/issues/251)) ([7f651ec](https://github.com/johncarmack1984/lux/commit/7f651ec95c498fc48449a515bbd1f72225402434))
* **presets:** scope preset activation per fixture ([#250](https://github.com/johncarmack1984/lux/issues/250)) ([354a36c](https://github.com/johncarmack1984/lux/commit/354a36c6d32bd27a3e6bcd54b095bcdd879c0fe9))

## [1.9.2](https://github.com/johncarmack1984/lux/compare/v1.9.1...v1.9.2) (2026-07-20)


### Bug Fixes

* **buffer:** stop the buffer read from driving the rig ([#241](https://github.com/johncarmack1984/lux/issues/241)) ([5197123](https://github.com/johncarmack1984/lux/commit/5197123241b5d5e3579e99850856ca344587f093))

## [1.9.1](https://github.com/johncarmack1984/lux/compare/v1.9.0...v1.9.1) (2026-07-20)


### Bug Fixes

* **pairing:** prefer IPv4 for the rendezvous so dual-stack ends line up ([#237](https://github.com/johncarmack1984/lux/issues/237)) ([06f3ed6](https://github.com/johncarmack1984/lux/commit/06f3ed6c8fa67131b7c327260154909094025c4a))

## [1.9.0](https://github.com/johncarmack1984/lux/compare/v1.8.0...v1.9.0) (2026-07-20)


### Features

* **shares:** invite, manage, and revoke from the setup that is shared ([#232](https://github.com/johncarmack1984/lux/issues/232)) ([cf20a5d](https://github.com/johncarmack1984/lux/commit/cf20a5d0229227a777bf18d8351bcdf9790047b2))
* **shares:** let a guest drive a setup someone shared with them ([#231](https://github.com/johncarmack1984/lux/issues/231)) ([88497e5](https://github.com/johncarmack1984/lux/commit/88497e5654c13dac762f48cc19f6b3647c641991))
* **shares:** let a guest see a setup someone shared with them ([#230](https://github.com/johncarmack1984/lux/issues/230)) ([139d09a](https://github.com/johncarmack1984/lux/commit/139d09a33193ea48d956d962f4a4df0588cc8949))
* **shares:** publish the retained compiled setup for shared setups ([#226](https://github.com/johncarmack1984/lux/issues/226)) ([bc37d56](https://github.com/johncarmack1984/lux/commit/bc37d561a5bfe1b042003890c714750925d3324c))


### Bug Fixes

* **auth:** pair by /64 network, not exact IP, so IPv6 clients rendezvous ([#233](https://github.com/johncarmack1984/lux/issues/233)) ([76431f8](https://github.com/johncarmack1984/lux/commit/76431f8d77009ef7cb42ae027deeb2af438c02f3))

## [1.8.0](https://github.com/johncarmack1984/lux/compare/v1.7.1...v1.8.0) (2026-07-20)


### Features

* **desktop:** claim-code pairing — Add-device UI, device list, and revoke ([#224](https://github.com/johncarmack1984/lux/issues/224)) ([a99a6a2](https://github.com/johncarmack1984/lux/commit/a99a6a28897abe580acb7d7bc06c89b684ce2f0a))
* **node:** claim-code pairing — unpaired-boot state machine and `pair` ([#221](https://github.com/johncarmack1984/lux/issues/221)) ([03eae60](https://github.com/johncarmack1984/lux/commit/03eae603e48362c0a3f7d7e9cebea89a15fb18c3))
* **shares:** grant a contact control of one setup (shared control, phase 1) ([#223](https://github.com/johncarmack1984/lux/issues/223)) ([f9276ee](https://github.com/johncarmack1984/lux/commit/f9276ee233124b6d0c95b9354e92191bf6d72a65))


### Bug Fixes

* **shares:** make the retained-config clear fallible, and carry the runbook in-repo ([#225](https://github.com/johncarmack1984/lux/issues/225)) ([05cc2ec](https://github.com/johncarmack1984/lux/commit/05cc2ec6b09e6cb695b8c7206e914853f08eaefe))

## [1.7.1](https://github.com/johncarmack1984/lux/compare/v1.7.0...v1.7.1) (2026-07-19)


### Bug Fixes

* **auth:** pairing follow-ups — grant identity fields and a visible deletion blast radius ([#212](https://github.com/johncarmack1984/lux/issues/212)) ([7e9c9de](https://github.com/johncarmack1984/lux/commit/7e9c9dec65439333a4fe7c7ee964e5d0ca5936f4))
* **ui:** make presets toggle and restore the frame they replaced ([#213](https://github.com/johncarmack1984/lux/issues/213)) ([517eea7](https://github.com/johncarmack1984/lux/commit/517eea700e8e29d879f6176177321a4779ecb7d1))
* **ui:** merge the setup switcher and manager into one dropdown ([#216](https://github.com/johncarmack1984/lux/issues/216)) ([96e12bb](https://github.com/johncarmack1984/lux/commit/96e12bb6096eda4b1e78a8159d5be350a2f2bf92))

## [1.7.0](https://github.com/johncarmack1984/lux/compare/v1.6.0...v1.7.0) (2026-07-19)


### Features

* **node:** sessions record the app client that minted them ([#210](https://github.com/johncarmack1984/lux/issues/210)) ([46fc216](https://github.com/johncarmack1984/lux/commit/46fc216cdc2e0d3d2302f99fe60c7ee74ed36cb3))


### Bug Fixes

* **ui:** drop the dialog slide-in/out utilities that skewed the open animation ([#209](https://github.com/johncarmack1984/lux/issues/209)) ([a389783](https://github.com/johncarmack1984/lux/commit/a3897833d99e7f63f24a7375223c6dd33d3313e3))

## [1.6.0](https://github.com/johncarmack1984/lux/compare/v1.5.0...v1.6.0) (2026-07-19)


### Features

* **auth:** stage the device-pairing foundations ([#206](https://github.com/johncarmack1984/lux/issues/206)) ([1a6cc9d](https://github.com/johncarmack1984/lux/commit/1a6cc9d576db7c3a2f93923e7151d63e78d5e534))
* **auth:** the device-pairing grant — routes, trigger path, device mint ([#208](https://github.com/johncarmack1984/lux/issues/208)) ([4cdbd3d](https://github.com/johncarmack1984/lux/commit/4cdbd3d96aff2e22c81cc95423b8f381c74aa9a2))

## [1.5.0](https://github.com/johncarmack1984/lux/compare/v1.4.0...v1.5.0) (2026-07-18)


### Features

* **auth:** carry the apple auth endpoint ([#204](https://github.com/johncarmack1984/lux/issues/204)) ([49127b8](https://github.com/johncarmack1984/lux/commit/49127b8606a5ebe3966744c64abe6182af542b71))

## [1.4.0](https://github.com/johncarmack1984/lux/compare/v1.3.3...v1.4.0) (2026-07-18)


### Features

* **auth:** add the sign in with apple backend ([#199](https://github.com/johncarmack1984/lux/issues/199)) ([91aad2a](https://github.com/johncarmack1984/lux/commit/91aad2a4c91a1cfa3948d5cc7df0497db6e892a3))
* **auth:** native sign in with apple on iOS and the Mac App Store ([#200](https://github.com/johncarmack1984/lux/issues/200)) ([44ed35d](https://github.com/johncarmack1984/lux/commit/44ed35d2ad4f03a855a25b397384719002da04fd))


### Bug Fixes

* **ios:** wire sign in with apple into the Xcode project ([#203](https://github.com/johncarmack1984/lux/issues/203)) ([a48847e](https://github.com/johncarmack1984/lux/commit/a48847e3bff18778bf63c720c2b5835b4e540797))
* **release:** keep store notes on the release, not main ([#196](https://github.com/johncarmack1984/lux/issues/196)) ([e0699b4](https://github.com/johncarmack1984/lux/commit/e0699b41061191a21277820488891a54403d347c))
* **release:** refuse dispatch rebuilds of served macOS artifacts ([#194](https://github.com/johncarmack1984/lux/issues/194)) ([5e61e31](https://github.com/johncarmack1984/lux/commit/5e61e3105d3b4c9bab2f2735d18d37e250d059f7))

## [1.3.3](https://github.com/johncarmack1984/lux/compare/v1.3.2...v1.3.3) (2026-07-18)


### Bug Fixes

* **authorizer:** grant iot:RetainPublish for the ctl space ([#189](https://github.com/johncarmack1984/lux/issues/189)) ([8cc283b](https://github.com/johncarmack1984/lux/commit/8cc283be74c3c031335508452404c4cca271fd3d))
* **desktop:** register tauri-plugin-positioner and forward tray events ([#191](https://github.com/johncarmack1984/lux/issues/191)) ([48ab65f](https://github.com/johncarmack1984/lux/commit/48ab65f39fef6f2ce29c86b35e16fd444875893a))

## [1.3.2](https://github.com/johncarmack1984/lux/compare/v1.3.1...v1.3.2) (2026-07-18)


### Bug Fixes

* **release:** approve only the branch tip's held gate run ([#187](https://github.com/johncarmack1984/lux/issues/187)) ([29afa72](https://github.com/johncarmack1984/lux/commit/29afa72f11489bc6554bb572848c0e176bc38d61))
* **release:** mask runtime-fetched secrets before they enter GITHUB_ENV ([#181](https://github.com/johncarmack1984/lux/issues/181)) ([d4ace88](https://github.com/johncarmack1984/lux/commit/d4ace88e5dbac0154bac95a430bfc3070c1adff2))
* **release:** remove the GitHub App from the release pipeline ([#184](https://github.com/johncarmack1984/lux/issues/184)) ([55b6a8f](https://github.com/johncarmack1984/lux/commit/55b6a8fc0bfc641f92f39b3d7782f9f4299ca5db))
* **release:** unstick the stamp tripwire and approve held gate runs ([#185](https://github.com/johncarmack1984/lux/issues/185)) ([cb3a213](https://github.com/johncarmack1984/lux/commit/cb3a21382544fb05ac25cd07271587c4e7d75169))

## [1.3.1](https://github.com/johncarmack1984/lux/compare/v1.3.0...v1.3.1) (2026-07-18)


### Bug Fixes

* **infra:** grant the terraform-apply role lambda alias actions ([#180](https://github.com/johncarmack1984/lux/issues/180)) ([c9b9921](https://github.com/johncarmack1984/lux/commit/c9b9921a247491b7f8a167c1d87e9031352b7871))
* **node:** make install runnable without a tty ([#178](https://github.com/johncarmack1984/lux/issues/178)) ([3a34b82](https://github.com/johncarmack1984/lux/commit/3a34b82b293b18302387de7565aed56be0ffccd0))
* **release:** restore the App token to release-please ([#177](https://github.com/johncarmack1984/lux/issues/177)) ([055a086](https://github.com/johncarmack1984/lux/commit/055a086607c13951705a0edff1436772e3e51cab))

## [1.3.0](https://github.com/johncarmack1984/lux/compare/v1.2.0...v1.3.0) (2026-07-18)


### Features

* **node:** headless lux-node for an always-on Linux box ([#173](https://github.com/johncarmack1984/lux/issues/173)) ([cb37192](https://github.com/johncarmack1984/lux/commit/cb371923bad61c6867fc8481e447531949538505))
* **node:** pick the setup by name at install ([#175](https://github.com/johncarmack1984/lux/issues/175)) ([a28e8e0](https://github.com/johncarmack1984/lux/commit/a28e8e0c41d17e0aaf61a11b72f3c90e5a69cac6))
* **node:** self-installing binary + release asset ([#174](https://github.com/johncarmack1984/lux/issues/174)) ([33521c5](https://github.com/johncarmack1984/lux/commit/33521c5ed3c80956e227e339cd61c8ea6eb16b1d))


### Bug Fixes

* **ci:** finish superseded runs on release branches ([#171](https://github.com/johncarmack1984/lux/issues/171)) ([bed3e2d](https://github.com/johncarmack1984/lux/commit/bed3e2d078bc6099d716dabd8e7790b096d5e3e2))
* **store-notes:** never redraft an existing file ([#170](https://github.com/johncarmack1984/lux/issues/170)) ([5322e21](https://github.com/johncarmack1984/lux/commit/5322e215f2da3c184fbf3da756e5b442dbae3762))
* **ui:** 44px minimum touch width on vertical faders ([#161](https://github.com/johncarmack1984/lux/issues/161)) ([b8249fc](https://github.com/johncarmack1984/lux/commit/b8249fc9205c406672ba0dd4a68f57836882b6dd))
* **ui:** collapse the view links into a nav dropdown ([#163](https://github.com/johncarmack1984/lux/issues/163)) ([ccb7ea9](https://github.com/johncarmack1984/lux/commit/ccb7ea95c1d24b447f01d8b642a24df2246d5175))
* **ui:** fit the universe desk to the viewport ([#167](https://github.com/johncarmack1984/lux/issues/167)) ([451da21](https://github.com/johncarmack1984/lux/commit/451da21b5d9a96843af3a75d336626371c000285))
* **ui:** label universe channels from the active patch only ([#164](https://github.com/johncarmack1984/lux/issues/164)) ([a43dad5](https://github.com/johncarmack1984/lux/commit/a43dad580aed66595c6cde8d904387e532fd46e9))
* **ui:** presets on both views, default preset removed ([#165](https://github.com/johncarmack1984/lux/issues/165)) ([1054331](https://github.com/johncarmack1984/lux/commit/10543317f791ad58626f29cb5d7df94de670edf8))

## [1.2.0](https://github.com/johncarmack1984/lux/compare/v1.1.0...v1.2.0) (2026-07-18)


### Features

* **ios:** associated domains for password autofill ([#156](https://github.com/johncarmack1984/lux/issues/156)) ([26b2387](https://github.com/johncarmack1984/lux/commit/26b23879f2155070be228653030d26214defa1c1))
* **remote:** apply ctl frames on the user channel ([#154](https://github.com/johncarmack1984/lux/issues/154)) ([2359e8b](https://github.com/johncarmack1984/lux/commit/2359e8b7600a6bc688304694853f683bf491fad0))
* **remote:** ctl wire contract and authorizer publish policy ([#152](https://github.com/johncarmack1984/lux/issues/152)) ([1f9fb6c](https://github.com/johncarmack1984/lux/commit/1f9fb6c499cb8639cab2357e1904042c62f85bd3))
* **remote:** publish local control to the user channel ([#155](https://github.com/johncarmack1984/lux/issues/155)) ([d3ae259](https://github.com/johncarmack1984/lux/commit/d3ae2594e90803d7106e2ac6f2cc7fc243ef088e))


### Bug Fixes

* **account:** key credential autofill off the username token ([#160](https://github.com/johncarmack1984/lux/issues/160)) ([376b303](https://github.com/johncarmack1984/lux/commit/376b303cc682433dd99e522b204d206647304c18))
* **ios:** keep the stored session readable at locked launch ([#157](https://github.com/johncarmack1984/lux/issues/157)) ([8ec54e3](https://github.com/johncarmack1984/lux/commit/8ec54e3d7c37e861bd7c1720b1d674dac89cfcee))
* **remote:** isolate the ctl subscribe and hold off echoes during input ([#159](https://github.com/johncarmack1984/lux/issues/159)) ([aecea1e](https://github.com/johncarmack1984/lux/commit/aecea1e99fe01528d84b415b1118fe45af019cfc))

## [1.1.0](https://github.com/johncarmack1984/lux/compare/v0.18.0...v1.1.0) (2026-07-16)


### Miscellaneous Chores

* align app versioning with the App Store releases ([#146](https://github.com/johncarmack1984/lux/issues/146)) ([a5a1d78](https://github.com/johncarmack1984/lux/commit/a5a1d78a062419ccc65762486453e82beae40e03))

## [0.18.0](https://github.com/johncarmack1984/lux/compare/v0.17.0...v0.18.0) (2026-07-16)


### Features

* slider orientation setting with a vertical console desk default ([#142](https://github.com/johncarmack1984/lux/issues/142)) ([6f7b3e6](https://github.com/johncarmack1984/lux/commit/6f7b3e61d15615f78a86a5d8a6feb72dfb06e202))


### Bug Fixes

* collapsible fixture cards ([#144](https://github.com/johncarmack1984/lux/issues/144)) ([0966fa4](https://github.com/johncarmack1984/lux/commit/0966fa459874d1cee0baf51a3f3cefff5471d273))

## [0.17.0](https://github.com/johncarmack1984/lux/compare/v0.16.0...v0.17.0) (2026-07-10)


### Features

* **ios:** enable multicast networking entitlement ([#137](https://github.com/johncarmack1984/lux/issues/137)) ([925f9c4](https://github.com/johncarmack1984/lux/commit/925f9c48078f9d65cbd622b167edfc8c1003b202))

## [0.16.0](https://github.com/johncarmack1984/lux/compare/v0.15.0...v0.16.0) (2026-07-08)


### Features

* reading light preset in the fixture color picker ([#135](https://github.com/johncarmack1984/lux/issues/135)) ([49760ea](https://github.com/johncarmack1984/lux/commit/49760ea9d131ebf86322e423481afa9019063beb))

## [0.15.0](https://github.com/johncarmack1984/lux/compare/v0.14.0...v0.15.0) (2026-07-08)


### Features

* ship Mac App Store builds to TestFlight on release ([#132](https://github.com/johncarmack1984/lux/issues/132)) ([5d1fd43](https://github.com/johncarmack1984/lux/commit/5d1fd43921c5d0e4ef0acc1e3e8bba91e8be0513))

## [0.14.0](https://github.com/johncarmack1984/lux/compare/v0.13.1...v0.14.0) (2026-07-08)


### Features

* show the app version in the footer ([#129](https://github.com/johncarmack1984/lux/issues/129)) ([f49ad17](https://github.com/johncarmack1984/lux/commit/f49ad170d680f1107373155a8f1f59e4a3878ae7))

## [0.13.1](https://github.com/johncarmack1984/lux/compare/v0.13.0...v0.13.1) (2026-07-04)


### Bug Fixes

* **ci:** guard the site CloudFront alias lookup against null aliases ([#113](https://github.com/johncarmack1984/lux/issues/113)) ([99eb934](https://github.com/johncarmack1984/lux/commit/99eb93465a24c55ec0ee984066eef57af182420c))
* **desktop:** reflect account and patch state on iOS ([#114](https://github.com/johncarmack1984/lux/issues/114)) ([0f47a5f](https://github.com/johncarmack1984/lux/commit/0f47a5f092df9e33324fcb37167c7ccbe9607cee))
* **desktop:** reflect DMX, sync, and channel state on iOS ([#116](https://github.com/johncarmack1984/lux/issues/116)) ([0e24fab](https://github.com/johncarmack1984/lux/commit/0e24fab8679d98d019adafcc2703a2dcb98f5658))
* **desktop:** register the data-protection keychain store on iOS ([#112](https://github.com/johncarmack1984/lux/issues/112)) ([cd8ebd1](https://github.com/johncarmack1984/lux/commit/cd8ebd18ed09955dadde57656d9750b3db69f4e9))
* **sync-api:** install a JWT crypto backend so verification works ([#118](https://github.com/johncarmack1984/lux/issues/118)) ([c003af9](https://github.com/johncarmack1984/lux/commit/c003af9a17a3fc32e607d21568dde42ce7eb3a66))

## [0.13.0](https://github.com/johncarmack1984/lux/compare/v0.12.2...v0.13.0) (2026-07-04)


### Features

* in-app account deletion ([#106](https://github.com/johncarmack1984/lux/issues/106)) ([8158859](https://github.com/johncarmack1984/lux/commit/8158859353a1a1595f04418347b03146920bc118))
* product site at lux.johncarmack.com + shared @lux/ui package ([#109](https://github.com/johncarmack1984/lux/issues/109)) ([68f71a3](https://github.com/johncarmack1984/lux/commit/68f71a31db45b55fa87f9621db2c94bf8f59288e))

## [0.12.2](https://github.com/johncarmack1984/lux/compare/v0.12.1...v0.12.2) (2026-07-03)


### Bug Fixes

* **desktop:** persist the live universe across restarts ([#99](https://github.com/johncarmack1984/lux/issues/99)) ([a0c8e60](https://github.com/johncarmack1984/lux/commit/a0c8e6096e2165278b1c069fdd73e934019b762b))

## [0.12.1](https://github.com/johncarmack1984/lux/compare/v0.12.0...v0.12.1) (2026-07-03)


### Bug Fixes

* **bot:** rename the crate to lux-discord-bot to match its Lambda function ([#95](https://github.com/johncarmack1984/lux/issues/95)) ([a22fcf6](https://github.com/johncarmack1984/lux/commit/a22fcf60154c5b105addbd21824b759efd443ab9))

## [0.12.0](https://github.com/johncarmack1984/lux/compare/v0.11.0...v0.12.0) (2026-07-03)


### Features

* environment values as generated data — endpoints.prod.json, no env files ([#93](https://github.com/johncarmack1984/lux/issues/93)) ([bd9bd00](https://github.com/johncarmack1984/lux/commit/bd9bd00c6e80f61c7d81b7e3ae316618d77f37ec))

## [0.11.0](https://github.com/johncarmack1984/lux/compare/v0.10.0...v0.11.0) (2026-07-03)


### Features

* **sync:** shared wire contract + realtime change nudges over IoT WebSocket ([#89](https://github.com/johncarmack1984/lux/issues/89)) ([68b882b](https://github.com/johncarmack1984/lux/commit/68b882bfb4e1472c6965b243ad1c2af25a14eeec))

## [0.10.0](https://github.com/johncarmack1984/lux/compare/v0.9.0...v0.10.0) (2026-06-30)


### Features

* in-app DMX output picker in the manage-setups popover ([#79](https://github.com/johncarmack1984/lux/issues/79)) ([1990588](https://github.com/johncarmack1984/lux/commit/1990588d2b6fcc79f3326b1aacc04de1f13fb8d2))

## [0.9.0](https://github.com/johncarmack1984/lux/compare/v0.8.0...v0.9.0) (2026-06-26)


### Features

* sync-status indicator, pull-on-focus, and offline-retry backoff ([#73](https://github.com/johncarmack1984/lux/issues/73)) ([d57885f](https://github.com/johncarmack1984/lux/commit/d57885f6da772ba1366b515ad177cbd6581bd137))

## [0.8.0](https://github.com/johncarmack1984/lux/compare/v0.7.0...v0.8.0) (2026-06-25)


### Features

* accounts and cloud sync of setups ([#62](https://github.com/johncarmack1984/lux/issues/62)) ([11040e2](https://github.com/johncarmack1984/lux/commit/11040e288fc2b1da5086e212ebb74282d7acad41))


### Bug Fixes

* bake Cognito config into the build so accounts work in releases ([#65](https://github.com/johncarmack1984/lux/issues/65)) ([168ee1c](https://github.com/johncarmack1984/lux/commit/168ee1cca31430687cbd1588c535c0ebc7a4d6bf))

## [0.7.0](https://github.com/johncarmack1984/lux/compare/v0.6.1...v0.7.0) (2026-06-25)


### Features

* add named setups, each a fixture patch bound to a DMX universe ([#60](https://github.com/johncarmack1984/lux/issues/60)) ([8208e40](https://github.com/johncarmack1984/lux/commit/8208e40eec0e8e6669a781e45fe0be10365b8f9e))

## [0.6.1](https://github.com/johncarmack1984/lux/compare/v0.6.0...v0.6.1) (2026-06-25)


### Bug Fixes

* keep src-tauri/Cargo.lock in sync with the released version ([#58](https://github.com/johncarmack1984/lux/issues/58)) ([b3d3569](https://github.com/johncarmack1984/lux/commit/b3d356957a254344672bcb861b7132988b11030c))

## [0.6.0](https://github.com/johncarmack1984/lux/compare/v0.5.0...v0.6.0) (2026-06-25)


### Features

* add fixtures with patching, presets, and role-aware color mixing ([#57](https://github.com/johncarmack1984/lux/issues/57)) ([f3ea72f](https://github.com/johncarmack1984/lux/commit/f3ea72f6a0d3c1a721d6f1160b99dc03cb3950ad))
* drive the full 512-channel DMX universe ([#55](https://github.com/johncarmack1984/lux/issues/55)) ([3040b8a](https://github.com/johncarmack1984/lux/commit/3040b8a1c0532a8dcb991ca90ab9d4957493fb8a))

## [0.5.0](https://github.com/johncarmack1984/lux/compare/v0.4.1...v0.5.0) (2026-06-24)


### Features

* add network DMX output (sACN/E1.31) with auto-detected device selection ([#53](https://github.com/johncarmack1984/lux/issues/53)) ([b9b0f2b](https://github.com/johncarmack1984/lux/commit/b9b0f2b7716087d1d32dc16bb13577e0e61441fb))

## [0.4.1](https://github.com/johncarmack1984/lux/compare/v0.4.0...v0.4.1) (2026-06-24)


### Bug Fixes

* **deps:** patch glib to clear RUSTSEC-2024-0429 ([#51](https://github.com/johncarmack1984/lux/issues/51)) ([766e8dc](https://github.com/johncarmack1984/lux/commit/766e8dc19300c092419187c029fc3e0c6c1e18b4))

## [0.4.0](https://github.com/johncarmack1984/lux/compare/v0.3.3...v0.4.0) (2026-06-24)


### Features

* migrate frontend to Vite + TanStack Router ([#49](https://github.com/johncarmack1984/lux/issues/49)) ([9091206](https://github.com/johncarmack1984/lux/commit/9091206f22d4d65a5665812a46f1c8aef1b7c20d))

## [0.3.3](https://github.com/johncarmack1984/lux/compare/v0.3.2...v0.3.3) (2026-06-23)


### Bug Fixes

* channel persistence, slider throttling, and dead-code cleanup ([#47](https://github.com/johncarmack1984/lux/issues/47)) ([c94a9a1](https://github.com/johncarmack1984/lux/commit/c94a9a15f323718436d2d73d542ab2ea293ec5eb))

## [0.3.2](https://github.com/johncarmack1984/lux/compare/v0.3.1...v0.3.2) (2026-06-18)


### Bug Fixes

* **deps:** align [@tauri-apps](https://github.com/tauri-apps) JS packages to tauri 2.11 ([#42](https://github.com/johncarmack1984/lux/issues/42)) ([bdbdc2e](https://github.com/johncarmack1984/lux/commit/bdbdc2ebfa55a4c4dc6fe612d3386d61c01c9ef3))

## [0.3.1](https://github.com/johncarmack1984/lux/compare/v0.3.0...v0.3.1) (2026-06-18)


### Bug Fixes

* **deps:** upgrade tauri 2.9.3 -&gt; 2.11.3 (GHSA-7gmj-67g7-phm9) ([#40](https://github.com/johncarmack1984/lux/issues/40)) ([ba3c2b7](https://github.com/johncarmack1984/lux/commit/ba3c2b7fcdcbf1c357ad2d8e167b191a65db3f7e))

## [0.3.0](https://github.com/johncarmack1984/lux/compare/v0.2.2...v0.3.0) (2026-06-18)


### Features

* sign and notarize macOS releases (Developer ID + notarization) ([#37](https://github.com/johncarmack1984/lux/issues/37)) ([e3e555b](https://github.com/johncarmack1984/lux/commit/e3e555b271cbee91da95f3eb4c46b7839f4a2b96))

## [0.2.2](https://github.com/johncarmack1984/lux/compare/v0.2.1...v0.2.2) (2026-06-18)


### Bug Fixes

* use a password-protected updater key from a JSON secret ([#35](https://github.com/johncarmack1984/lux/issues/35)) ([8c67a62](https://github.com/johncarmack1984/lux/commit/8c67a62c56e198276e2349ded4aff3ac8d7fca2a))

## [0.2.1](https://github.com/johncarmack1984/lux/compare/v0.2.0...v0.2.1) (2026-06-18)


### Bug Fixes

* pin updater/process JS plugins to match the Rust crates ([#32](https://github.com/johncarmack1984/lux/issues/32)) ([34c3aa3](https://github.com/johncarmack1984/lux/commit/34c3aa3c649849d9682b1bdfad9ba9569c46cf5b))

## [0.2.0](https://github.com/johncarmack1984/lux/compare/v0.1.1...v0.2.0) (2026-06-18)


### Features

* in-app auto-updater (tauri-plugin-updater) ([#30](https://github.com/johncarmack1984/lux/issues/30)) ([44762ef](https://github.com/johncarmack1984/lux/commit/44762efb1eb1f20018e8f366fbb47231b5e2e16a))

## [0.1.1](https://github.com/johncarmack1984/lux/compare/v0.1.0...v0.1.1) (2026-06-18)


### Bug Fixes

* revert the breaking cargo bump ([#21](https://github.com/johncarmack1984/lux/issues/21)) + guard tauri in dependabot ([c8c35ba](https://github.com/johncarmack1984/lux/commit/c8c35ba7f67b6e2c79829a2e940f93b730a6cbf4))
* type-only import so next build / tauri build resolves ([da6ae57](https://github.com/johncarmack1984/lux/commit/da6ae574db3f51b03e8ade90f1f0b68f7b4f2464))
* use type-only import for ChannelProps so next build resolves ([b977d82](https://github.com/johncarmack1984/lux/commit/b977d82344acfa855f0e0141961a31928ca471cd))

## [0.1.0](https://github.com/johncarmack1984/lux/compare/v0.0.3...v0.1.0) (2026-06-18)


### Continuous Integration

* add release pipeline (release-please + tauri-action) ([98f5d02](https://github.com/johncarmack1984/lux/commit/98f5d024d5aedb469740a097f42affaef790519a))
